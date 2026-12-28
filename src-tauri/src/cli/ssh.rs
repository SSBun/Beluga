//! Explicit interactive SSH session. OpenSSH owns authentication, the PTY and signals.
use std::{
    env,
    io::{self, IsTerminal, Write},
    os::unix::process::CommandExt,
    process::Command,
};

use crate::input_safety::{connect_bounded, read_message};
use std::time::Duration;

const USAGE: &str = "Usage: beluga ssh [--extension command] [-p port] [-i identity_file] [-F config_file] [user@]host\nStarts an interactive remote Zsh with session-only completions. Press Tab to complete.\nStatic specs use a temporary SSH Unix socket forward. --extension shares one enabled global rule with this host.\nRequires a Linux host with sh, mktemp and zsh. No remote command is accepted.";

fn channel(ssh: &mut Command, extension: Option<&str>) -> Option<String> {
    let home = std::path::PathBuf::from(env::var_os("HOME")?);
    let socket = crate::integrations::application_data_dir(&home).join("broker.sock");
    let timeout = Duration::from_millis(350);
    let mut broker = connect_bounded(&socket, timeout).ok()?;
    broker.set_read_timeout(Some(timeout)).ok()?;
    broker.set_write_timeout(Some(timeout)).ok()?;
    let id = env::var("BELUGA_SESSION_ID").ok()?;
    let zle = env::var("BELUGA_ZLE_SESSION").ok().as_deref() == Some(id.as_str());
    let request =
        serde_json::json!({"kind":"sshOpen","sessionId":id,"extension":extension,"zle":zle});
    writeln!(broker, "{request}").ok()?;
    let reply = read_message(&mut io::BufReader::new(broker)).ok()??;
    let endpoint = uuid::Uuid::parse_str(reply["endpoint"].as_str()?)
        .ok()?
        .simple();
    let key = uuid::Uuid::parse_str(reply["key"].as_str()?).ok()?.simple();
    let stream_panel = zle && reply["zle"] == true;
    if zle && !stream_panel {
        return None;
    }
    let remote = format!("/tmp/beluga-{}.sock", uuid::Uuid::new_v4().simple());
    ssh.arg("-R")
        .arg(format!("{remote}:/tmp/beluga-{endpoint}.sock"));
    let transport = if stream_panel { "stream" } else { "osc" };
    Some(format!(
        "typeset -g _bg_socket={remote} _bg_secret={key} _bg_transport={transport}\n"
    ))
}

fn bootstrap(ssh: &mut Command, extension: Option<&str>) -> String {
    // The SSH server passes a command string to the login shell. Only ship
    // constant, quoted source. Never interpolate the destination or local data.
    let mut init = include_str!("../../shell/remote.zsh").to_owned();
    let enabled = env::var_os("HOME")
        .map(std::path::PathBuf::from)
        .map(|home| crate::integrations::application_data_dir(&home).join("settings.json"))
        .and_then(|path| std::fs::read(path).ok())
        .and_then(|data| serde_json::from_slice(&data).ok())
        .is_none_or(|settings| {
            crate::app::completion_enabled(&settings) && crate::app::ssh_panel_enabled(&settings)
        });
    if enabled && env::var("BELUGA_SSH_PANEL").as_deref() == Ok("1") {
        let zle = env::var("BELUGA_SESSION_ID")
            .is_ok_and(|id| env::var("BELUGA_ZLE_SESSION").ok() == Some(id));
        let channel = channel(ssh, extension);
        if !zle || channel.is_some() {
            init.push_str(channel.as_deref().unwrap_or_default());
            init.push_str(include_str!("../../shell/remote-panel.zsh"));
        }
    }
    let script = include_str!("../../shell/ssh-bootstrap.sh").replace("# BELUGA_REMOTE_ZSH", &init);
    format!("exec sh -c '{}'", script.replace('\'', "'\\''"))
}

pub(super) fn run(mut args: &[Option<&str>]) -> io::Result<u8> {
    if matches!(args, [Some("--help" | "-h")]) {
        println!("{USAGE}");
        return Ok(0);
    }
    let mut ssh = Command::new("/usr/bin/ssh");
    let mut extension = None;
    while let [Some(flag @ ("-p" | "-i" | "-F" | "--extension")), Some(value), rest @ ..] = args {
        if value.is_empty() || (*flag == "-p" && !matches!(value.parse::<u16>(), Ok(1..))) {
            eprintln!("{USAGE}");
            return Ok(2);
        }
        if *flag == "--extension" {
            if extension.is_some()
                || value.len() > 90
                || !value
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_.+-".contains(&b))
            {
                eprintln!("{USAGE}");
                return Ok(2);
            }
            extension = Some(*value);
        } else {
            ssh.args([flag, value]);
        }
        args = rest;
    }
    let host = match args {
        [Some(host)]
            if !host.is_empty()
                && !host.starts_with('-')
                && host
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"-_.:@%[]".contains(&b)) =>
        {
            *host
        }
        _ => {
            eprintln!("{USAGE}");
            return Ok(2);
        }
    };
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        eprintln!("beluga ssh requires an interactive terminal.");
        return Ok(2);
    }
    let script = bootstrap(&mut ssh, extension);
    ssh.args(["-t", "--", host]).arg(script);
    // Do not forward local session capabilities even with a broad SendEnv.
    for (key, _) in env::vars_os() {
        if key.as_encoded_bytes().starts_with(b"BELUGA_") {
            ssh.env_remove(key);
        }
    }
    if let Ok(id) = env::var("BELUGA_SESSION_ID") {
        if env::var_os("BELUGA_ACTIVE").is_some() {
            if uuid::Uuid::parse_str(&id).is_err()
                || env::var("BELUGA_SSH_LOCK").as_deref() != Ok("1")
            {
                eprintln!("Open a new terminal tab to enable SSH integration.");
                return Ok(2);
            }
            if env::var("BELUGA_ZLE_SESSION").ok().as_deref() != Some(id.as_str()) {
                let mut output = io::stdout().lock();
                write!(output, "\x1b]697;OSCLock={id}\x07")?;
                output.flush()?;
            }
        }
    }
    let error = ssh.exec();
    eprintln!("Could not start OpenSSH: {error}");
    Ok(1)
}
