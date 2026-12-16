mod ssh;

use std::{
    env, fs,
    io::{self, IsTerminal, Write},
    os::unix::fs::FileTypeExt,
    path::{Path, PathBuf},
    process::Command,
};

use crate::{
    integrations::{
        is_executable, literal_path, read_optional, startup_probe, IntegrationManager,
        LaunchScriptStatus,
    },
    service_status::{self, BrokerReply},
};

const HELP: &str = "Usage: beluga <command>\n\n  status         Check the local Beluga service.\n  doctor         Check the service and zsh integration.\n  doctor --fix   Repair Beluga's startup script and check again.\n  ssh            Start a remote Zsh session. See beluga ssh --help.\n  --help         Show this help.\n\nSSH returns the OpenSSH exit status.\nExit status: 0 if available or healthy, 1 if an issue remains, 2 for invalid usage.";

struct Output {
    writer: io::StdoutLock<'static>,
    color: bool,
    issues: usize,
    fixes: usize,
}

impl Output {
    fn new() -> Self {
        let writer = io::stdout().lock();
        let color = writer.is_terminal()
            && env::var_os("NO_COLOR").is_none()
            && env::var_os("TERM").as_deref() != Some("dumb".as_ref());
        Self {
            writer,
            color,
            issues: 0,
            fixes: 0,
        }
    }

    fn line(&mut self, text: &str) -> io::Result<()> {
        writeln!(self.writer, "{text}")
    }

    fn label(&mut self, label: &str, color: &str, text: &str) -> io::Result<()> {
        let padded = format!("[{label}]");
        if self.color {
            write!(self.writer, "\x1b[1;{color}m{padded}\x1b[0m")?;
        } else {
            self.writer.write_all(padded.as_bytes())?;
        }
        writeln!(
            self.writer,
            "{:width$}{text}",
            "",
            width = 16 - padded.len()
        )
    }

    fn ok(&mut self, text: &str) -> io::Result<()> {
        self.label("OK", "38;2;101;214;166", text)
    }

    fn issue(&mut self, label: &str, text: &str) -> io::Result<()> {
        self.issues += 1;
        let color = match label {
            "UNAVAILABLE" => "38;2;255;107;107",
            "FIXABLE" => "38;2;246;193;119",
            _ => "38;2;255;154;117",
        };
        self.label(label, color, text)
    }
}

pub fn run() -> u8 {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let args: Vec<_> = args.iter().map(|arg| arg.to_str()).collect();
    if let [Some("ssh"), rest @ ..] = args.as_slice() {
        return ssh::run(rest).unwrap_or_else(|error| {
            eprintln!("beluga ssh: {error}");
            1
        });
    }
    let mut output = Output::new();
    let result = match args.as_slice() {
        [] | [Some("--help" | "-h" | "help")] => output.line(HELP).map(|_| 0),
        [Some("status")] => check(&mut output, false, false),
        [Some("doctor")] => check(&mut output, true, false),
        [Some("doctor"), Some("--fix")] => check(&mut output, true, true),
        _ => output
            .line("Invalid command. Run beluga --help for usage.")
            .map(|_| 2),
    };
    match result {
        Ok(code) => code,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => u8::from(output.issues > 0),
        Err(_) => 1,
    }
}

fn unavailable(error: &io::Error) -> &'static str {
    match error.kind() {
        io::ErrorKind::NotFound => "Beluga service is not running. The local socket was not found.",
        io::ErrorKind::ConnectionRefused => "Connection to the local socket was refused.",
        io::ErrorKind::PermissionDenied => "Access to the local socket was denied.",
        io::ErrorKind::TimedOut => "The Beluga service did not respond in time.",
        _ => "The local socket did not return a valid Beluga service response.",
    }
}

fn check(output: &mut Output, doctor: bool, fix: bool) -> io::Result<u8> {
    let Some(home) = env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
    else {
        output.issue("UNAVAILABLE", "HOME must point to your home directory.")?;
        return Ok(1);
    };
    let service = service_status::query(&home);
    match &service {
        Ok(_) if doctor => output.ok("Beluga service is responding.")?,
        Ok(_) => output.label(
            "RUNNING",
            "38;2;101;214;166",
            "Beluga service is responding.",
        )?,
        Err(error) => {
            output.issue("UNAVAILABLE", unavailable(error))?;
            output.line("                Open Beluga and try again.")?;
            if !doctor {
                output.line("                Run beluga doctor for more details.")?;
            }
        }
    }
    if !doctor {
        return Ok(u8::from(service.is_err()));
    }

    let helper = match &service {
        Ok(BrokerReply::ServiceStatus {
            terminal_helper, ..
        }) => terminal_helper.clone(),
        Err(_) => crate::platform::application_path("com.ssbun.beluga")
            .map(|app| app.join("Contents/Resources/bin/beluga-term")),
    }
    .unwrap_or_else(|| {
        PathBuf::from("/Applications/Beluga.app/Contents/Resources/bin/beluga-term")
    });
    let helper_ok = is_executable(&helper);
    if helper_ok {
        output.ok("The Beluga terminal helper is executable.")?;
    } else {
        output.issue(
            "MANUAL",
            "The Beluga terminal helper is missing or is not executable. Reinstall Beluga.",
        )?;
        output.line(&format!("                {}", helper.display()))?;
    }

    let manager = IntegrationManager::new(home.clone(), helper.clone());
    let script = manager.launch_script_path();
    let can_fix = check_launch_script(output, &manager, &helper, fix)?;
    check_other_startup_hooks(output, &home.join(".zshenv"), &script)?;
    if let Ok(BrokerReply::ServiceStatus { accessibility, .. }) = service {
        if accessibility {
            output.ok("Beluga has macOS Accessibility permission.")?;
        } else {
            output.issue(
                "MANUAL",
                "Allow Beluga in System Settings > Privacy & Security > Accessibility.",
            )?;
        }
    } else {
        output.label(
            "INFO",
            "38;2;137;180;250",
            "Open Beluga to check its Accessibility permission.",
        )?;
    }
    output.line("")?;
    match (fix, output.issues, output.fixes) {
        (_, 0, 0) => output.line("No issues found.")?,
        (true, 0, _) => output.line("Fixed 1 issue. Open a new terminal to use the updated configuration.")?,
        (true, 1, 1) => output.line("Fixed 1 issue. 1 issue needs manual action. Open a new terminal after making changes.")?,
        (true, count, 1) => output.line(&format!("Fixed 1 issue. {count} issues need manual action. Open a new terminal after making changes."))?,
        (_, count, _) => output.line(&format!("Found {count} {}.{}", if count == 1 { "issue" } else { "issues" }, if can_fix { " Run beluga doctor --fix to repair the startup script." } else { "" }))?,
    }
    Ok(u8::from(output.issues != 0))
}

fn verified_application_helper(helper: &Path) -> bool {
    let Ok(helper) = helper.canonicalize() else {
        return false;
    };
    let Some(bundle) = helper
        .ancestors()
        .find(|path| path.extension().is_some_and(|ext| ext == "app"))
    else {
        return false;
    };
    (helper == bundle.join("Contents/Resources/bin/beluga-term")
        || helper == bundle.join("Contents/MacOS/beluga-term"))
        && is_executable(&helper)
        && Command::new("/usr/bin/codesign")
            .args(["--verify", "--strict", "-R=identifier \"com.ssbun.beluga\""])
            .arg(bundle)
            .output()
            .is_ok_and(|result| result.status.success())
}

fn check_launch_script(
    output: &mut Output,
    manager: &IntegrationManager,
    helper: &Path,
    fix: bool,
) -> io::Result<bool> {
    let path = manager.launch_script_path();
    let mut check = manager.launch_script_status();
    let fixable = matches!(check, Ok(LaunchScriptStatus::Moved { .. }))
        && verified_application_helper(helper);
    if fix && fixable {
        match manager.repair_launch_script() {
            Ok(Some(backup)) => {
                output.label("BACKUP", "38;2;137;180;250", &backup.display().to_string())?;
                output.label("FIXED", "38;2;101;214;166", "Updated the startup script to use the bundled beluga-term.")?;
                output.fixes += 1;
            }
            Ok(None) => {}
            Err(_) => output.issue("MANUAL", "Could not repair the startup script. Check the Beluga integration settings and try again.")?,
        }
        check = manager.launch_script_status();
    }
    match check {
        Ok(LaunchScriptStatus::Ready) => {
            if Command::new("/bin/zsh").arg("-fn").arg(&path).output().is_ok_and(|result| result.status.success()) {
                output.ok("The Beluga startup script passes the zsh syntax check.")?;
            } else {
                output.issue("MANUAL", "The Beluga startup script failed the zsh syntax check.")?;
            }
        }
        Ok(LaunchScriptStatus::Disabled) => output.label("INFO", "38;2;137;180;250", "Terminal integration is disabled. Enable it in Beluga if you want autocomplete.")?,
        Ok(LaunchScriptStatus::Missing) => output.issue("MANUAL", "The Beluga startup entry is missing. Install support from Terminal Integration in Beluga.")?,
        Ok(LaunchScriptStatus::Edited) => output.issue("MANUAL", "The Beluga startup entry has changes that require manual review.")?,
        Ok(LaunchScriptStatus::Moved { .. }) => {
            output.issue(if fixable && !fix { "FIXABLE" } else { "MANUAL" }, "The startup script points to a previous installation.")?;
            output.line(&format!("                {}", path.display()))?;
            if !fixable {
                output.line("                Open the installed Beluga app to locate its signed terminal helper.")?;
            }
        }
        Err(_) => output.issue("MANUAL", "Could not read the Beluga terminal integration. Check ~/.zshenv and the Beluga app data directory.")?,
    }
    Ok(fixable && !fix)
}

fn check_other_startup_hooks(
    output: &mut Output,
    startup: &Path,
    own_script: &Path,
) -> io::Result<()> {
    let Ok(Some(contents)) = read_optional(startup) else {
        return Ok(());
    };
    let Ok(text) = std::str::from_utf8(&contents) else {
        return Ok(());
    };
    for (index, line) in text.lines().enumerate() {
        // 检查生成脚本的固定引用形式。普通 Shell 语句不做推断或执行。
        let Some(path) = line
            .strip_prefix("[[ -r ")
            .and_then(|line| line.split_once(" ]] && source "))
            .and_then(|(test, source)| (test == source).then(|| literal_path(source)).flatten())
            .filter(|path| path != own_script)
        else {
            continue;
        };
        let Ok(Some(script)) = read_optional(&path) else {
            continue;
        };
        let Some((helper, socket)) = startup_probe(&script) else {
            continue;
        };
        let stale_socket = fs::symlink_metadata(&socket)
            .is_ok_and(|metadata| metadata.file_type().is_socket())
            && service_status::connection_refused(&socket);
        if !is_executable(&helper) || stale_socket {
            output.issue("MANUAL", &format!("~/.zshenv:{} loads a terminal integration with an unavailable helper or stale socket.", index + 1))?;
        }
    }
    Ok(())
}
