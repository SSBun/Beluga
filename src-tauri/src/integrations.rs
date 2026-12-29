use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    os::{
        fd::AsRawFd,
        unix::fs::{OpenOptionsExt, PermissionsExt},
    },
    path::{Path, PathBuf},
};

// Resolve from the running executable, so Cargo development cannot select a stale resource copy.
pub fn terminal_helper(executable: &Path) -> Option<PathBuf> {
    let directory = executable.parent()?;
    let helper = if directory.ends_with("Contents/MacOS") {
        directory.parent()?.join("Resources/bin/beluga-term")
    } else {
        directory.join("beluga-term")
    };
    helper.is_file().then_some(helper)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Terminal {
    Terminal,
    Iterm2,
    Ghostty,
    Kaku,
    Rex,
}
impl Terminal {
    pub const ALL: [Self; 5] = [
        Self::Terminal,
        Self::Iterm2,
        Self::Ghostty,
        Self::Kaku,
        Self::Rex,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::Terminal => "terminal",
            Self::Iterm2 => "iterm2",
            Self::Ghostty => "ghostty",
            Self::Kaku => "kaku",
            Self::Rex => "rex",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Terminal => "Terminal.app",
            Self::Iterm2 => "iTerm2",
            Self::Ghostty => "Ghostty",
            Self::Kaku => "Kaku",
            Self::Rex => "Rex",
        }
    }
    pub fn bundle(self) -> &'static str {
        match self {
            Self::Terminal => "com.apple.Terminal",
            Self::Iterm2 => "com.googlecode.iterm2",
            Self::Ghostty => "com.mitchellh.ghostty",
            Self::Kaku => "fun.tw93.kaku",
            Self::Rex => "com.superlogical.rex",
        }
    }
    pub fn program(self) -> &'static str {
        match self {
            Self::Terminal => "Apple_Terminal",
            Self::Iterm2 => "iTerm.app",
            Self::Ghostty => "ghostty",
            Self::Kaku => "Kaku",
            Self::Rex => "rex",
        }
    }
    pub fn from_program(program: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|terminal| terminal.program() == program)
    }
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Configuration {
    enabled: Vec<Terminal>,
}

pub struct IntegrationManager {
    home: PathBuf,
    binary: PathBuf,
    dir: PathBuf,
}
pub(crate) enum LaunchScriptStatus {
    Disabled,
    Ready,
    Missing,
    Edited,
    Moved {
        startup: Vec<u8>,
        script: Vec<u8>,
        mode: u32,
    },
}

const BEGIN: &str = "# >>> Beluga >>>\n";
const END: &str = "# <<< Beluga <<<\n";
pub fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

pub fn application_data_dir(home: &Path) -> PathBuf {
    home.join("Library/Application Support/Beluga")
}

// This choice depends on the local terminal and accessibility permissions.
// Keep it out of the settings synchronized to other Macs.
pub fn shell_mode(dir: &Path) -> &'static str {
    match fs::read_to_string(dir.join("shell-mode")).as_deref() {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => "zle",
        Ok("zle") => "zle",
        Ok("auto") => "auto",
        _ => "pty",
    }
}

impl IntegrationManager {
    pub fn new(home: PathBuf, binary: PathBuf) -> Self {
        let dir = application_data_dir(&home);
        Self { home, binary, dir }
    }
    fn configuration(&self) -> Result<Configuration, String> {
        match read_optional(&self.dir.join("integrations.json"))? {
            Some(bytes) => serde_json::from_slice(&bytes)
                .map_err(|e| format!("集成记录无效，未覆盖原文件：{e}")),
            None => Ok(Configuration::default()),
        }
    }
    fn block(&self) -> String {
        let script = shell_quote(&self.dir.join("shell/launch.zsh").to_string_lossy());
        format!("{BEGIN}[[ -r {script} ]] && source {script}\n{END}")
    }
    // Keep the signed bundle as the source for diagnostics. A shell ancestor
    // inside Beluga.app can be mistaken for the terminal by session switchers.
    fn runtime_binary(&self) -> PathBuf {
        if self.binary.ends_with("Contents/Resources/bin/beluga-term") {
            self.dir.join("shell/beluga-term")
        } else {
            self.binary.clone()
        }
    }

    fn sync_runtime(&self) -> Result<(), String> {
        let runtime = self.runtime_binary();
        if runtime == self.binary {
            return Ok(());
        }
        if !is_executable(&self.binary) {
            return Err("终端组件缺失或不可执行，未更新启动脚本".into());
        }
        let bytes = fs::read(&self.binary).map_err(|e| e.to_string())?;
        if fs::symlink_metadata(&runtime).is_ok_and(|m| {
            m.is_file() && m.permissions().mode() & 0o777 == 0o700 && m.len() == bytes.len() as u64
        }) && fs::read(&runtime).is_ok_and(|current| current == bytes)
        {
            return Ok(());
        }
        // Replace the inode so running shells keep their current executable.
        atomic_write(&runtime, &bytes, 0o700)
    }

    fn script(&self, config: &Configuration) -> String {
        self.script_for(config, &self.runtime_binary())
    }

    fn script_for(&self, config: &Configuration, path: &Path) -> String {
        let cases = config
            .enabled
            .iter()
            .map(|t| format!("  {}) export BELUGA_TERMINAL={} ;;", t.program(), t.id()))
            .collect::<Vec<_>>()
            .join("\n");
        let binary = shell_quote(&path.to_string_lossy());
        let socket = shell_quote(&self.dir.join("broker.sock").to_string_lossy());
        format!("# Beluga 管理的本地 zsh 入口，仅对所选终端生效。\n[[ -o interactive && -t 0 && -z ${{BELUGA_ACTIVE-}} && -z ${{SSH_CONNECTION-}} && -z ${{TMUX-}} && -z ${{STY-}} ]] || return 0\ncase ${{TERM_PROGRAM-}} in\n{cases}\n  *) return 0 ;;\nesac\nif [[ -x {binary} && -S {socket} ]] && {binary} --probe 2>/dev/null; then\n  exec {binary}\nfi\n")
    }
    pub(crate) fn launch_script_path(&self) -> PathBuf {
        self.dir.join("shell/launch.zsh")
    }

    pub(crate) fn launch_script_status(&self) -> Result<LaunchScriptStatus, String> {
        let config = self.configuration()?;
        if config.enabled.is_empty() {
            return Ok(LaunchScriptStatus::Disabled);
        }
        let startup = read_optional(&self.home.join(".zshenv"))?.unwrap_or_default();
        let block = self.block();
        let text = std::str::from_utf8(&startup).map_err(|e| e.to_string())?;
        if !text.contains(BEGIN) && !text.contains(END) {
            return Ok(LaunchScriptStatus::Missing);
        }
        if !text.starts_with(&block)
            || text.matches(BEGIN).count() != 1
            || text.matches(END).count() != 1
        {
            return Ok(LaunchScriptStatus::Edited);
        }
        let path = self.launch_script_path();
        let Some(script) = read_optional(&path)? else {
            return Ok(LaunchScriptStatus::Missing);
        };
        if script == self.script(&config).as_bytes() && is_executable(&self.runtime_binary()) {
            return Ok(LaunchScriptStatus::Ready);
        }
        let Some((binary, _)) = startup_probe(&script) else {
            return Ok(LaunchScriptStatus::Edited);
        };
        let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
        if !metadata.is_file() || self.script_for(&config, &binary).as_bytes() != script {
            return Ok(LaunchScriptStatus::Edited);
        }
        Ok(LaunchScriptStatus::Moved {
            startup,
            script,
            mode: metadata.permissions().mode() & 0o777,
        })
    }

    pub(crate) fn repair_launch_script(&self) -> Result<Option<PathBuf>, String> {
        // 未安装集成时无需创建锁文件。
        match self.launch_script_status()? {
            LaunchScriptStatus::Ready => {
                self.sync_runtime()?;
                return Ok(None);
            }
            LaunchScriptStatus::Moved { .. } => {}
            LaunchScriptStatus::Edited => {
                return Err("集成启动脚本已被编辑，未自动更新；请检查配置".into());
            }
            _ => return Ok(None),
        }
        let _lock = self.lock_configuration()?;
        let LaunchScriptStatus::Moved {
            startup,
            script,
            mode,
        } = self.launch_script_status()?
        else {
            return Ok(None);
        };
        if !is_executable(&self.binary) {
            return Err("终端组件缺失或不可执行，未更新启动脚本".into());
        }
        let path = self.launch_script_path();
        let updated = self.script(&self.configuration()?);
        let backups = self.dir.join("backups");
        fs::create_dir_all(&backups).map_err(|e| e.to_string())?;
        let backup = backups.join(format!("launch.zsh-{}", uuid::Uuid::new_v4()));
        atomic_write(&backup, &script, 0o600)?;
        if read_optional(&path)?.as_deref() != Some(script.as_slice())
            || read_optional(&self.home.join(".zshenv"))?.unwrap_or_default() != startup
        {
            return Err("集成配置在更新期间发生变化，未覆盖；请重试".into());
        }
        self.sync_runtime()?;
        atomic_write(&path, updated.as_bytes(), mode)?;
        Ok(Some(backup))
    }

    pub fn refresh_application_path(&self) -> Result<(), String> {
        self.repair_launch_script().map(|_| ())
    }

    fn lock_configuration(&self) -> Result<fs::File, String> {
        fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let lock = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(self.dir.join(".integrations.lock"))
            .map_err(|e| e.to_string())?;
        if !lock.metadata().is_ok_and(|metadata| metadata.is_file())
            || unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0
        {
            return Err("终端集成配置正在更新，请重试".into());
        }
        Ok(lock)
    }
    pub fn installed(&self, terminal: Terminal) -> Result<bool, String> {
        let config = self.configuration()?;
        if !config.enabled.contains(&terminal) {
            return Ok(false);
        }
        let startup = read_optional(&self.home.join(".zshenv"))?.unwrap_or_default();
        let script = read_optional(&self.dir.join("shell/launch.zsh"))?.unwrap_or_default();
        Ok(startup.starts_with(self.block().as_bytes())
            && script == self.script(&config).as_bytes()
            && is_executable(&self.binary)
            && is_executable(&self.runtime_binary()))
    }
    pub fn configure(&self, terminal: Terminal, enabled: bool) -> Result<(), String> {
        if enabled && !is_executable(&self.binary) {
            return Err("终端组件缺失或不可执行，请重新安装应用".into());
        }
        let _lock = self.lock_configuration()?;
        let mut config = self.configuration()?;
        config.enabled.retain(|item| *item != terminal);
        if enabled {
            config.enabled.push(terminal);
        }
        config.enabled.sort_by_key(|item| item.id());
        let startup = self.home.join(".zshenv");
        // 保留符号链接本身，原子替换其本机用户目录内的目标文件。
        let target = if fs::symlink_metadata(&startup).is_ok() {
            let target = startup.canonicalize().map_err(|e| e.to_string())?;
            if !target.starts_with(self.home.canonicalize().map_err(|e| e.to_string())?) {
                return Err("启动文件指向用户目录以外，未修改；请手动检查配置位置".into());
            }
            target
        } else {
            startup
        };
        let original = read_optional(&target)?;
        let text = std::str::from_utf8(original.as_deref().unwrap_or_default())
            .map_err(|_| "启动文件不是 UTF-8，未修改")?;
        let block = self.block();
        let clean = if text.contains(BEGIN) || text.contains(END) {
            if !text.starts_with(&block)
                || text.matches(BEGIN).count() != 1
                || text.matches(END).count() != 1
            {
                return Err("Beluga 配置区块不完整或已被编辑，未覆盖用户配置".into());
            }
            &text[block.len()..]
        } else {
            text
        };
        let updated = if config.enabled.is_empty() {
            clean.to_string()
        } else {
            format!("{block}{clean}")
        };
        fs::create_dir_all(self.dir.join("shell")).map_err(|e| e.to_string())?;
        fs::set_permissions(&self.dir, fs::Permissions::from_mode(0o700))
            .map_err(|e| e.to_string())?;
        if original.as_deref().unwrap_or_default() != updated.as_bytes() {
            if let Some(bytes) = &original {
                let backups = self.dir.join("backups");
                fs::create_dir_all(&backups).map_err(|e| e.to_string())?;
                atomic_write(
                    &backups.join(format!("zshenv-{}", uuid::Uuid::new_v4())),
                    bytes,
                    0o600,
                )?;
            }
        }
        if !config.enabled.is_empty() && is_executable(&self.binary) {
            self.sync_runtime()?;
        }
        let updates = [
            (
                self.dir.join("integrations.json"),
                serde_json::to_vec_pretty(&config).map_err(|e| e.to_string())?,
                0o600,
            ),
            (
                self.dir.join("shell/launch.zsh"),
                self.script(&config).into_bytes(),
                0o600,
            ),
            (
                target.clone(),
                updated.into_bytes(),
                fs::metadata(&target)
                    .map(|m| m.permissions().mode() & 0o777)
                    .unwrap_or(0o600),
            ),
        ];
        let mut previous = Vec::new();
        for (path, bytes, mode) in updates {
            let old = match read_optional(&path) {
                Ok(old) => old,
                Err(e) => return Err(rollback(&previous, e)),
            };
            if path == target && old != original {
                return Err(rollback(
                    &previous,
                    "启动文件在安装期间发生变化，未覆盖；请重试".into(),
                ));
            }
            if old.as_deref() == Some(bytes.as_slice()) {
                continue;
            }
            let old_mode = fs::metadata(&path)
                .map(|m| m.permissions().mode() & 0o777)
                .unwrap_or(mode);
            if let Err(error) = atomic_write(&path, &bytes, mode) {
                return Err(rollback(&previous, error));
            }
            previous.push((path, old, old_mode));
        }
        Ok(())
    }
}
pub(crate) fn is_executable(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

pub(crate) fn literal_path(quoted: &str) -> Option<PathBuf> {
    let value = quoted
        .strip_prefix('\'')?
        .strip_suffix('\'')?
        .replace("'\\''", "'");
    let path = PathBuf::from(&value);
    (path.is_absolute() && shell_quote(&value) == quoted).then_some(path)
}

pub(crate) fn startup_probe(script: &[u8]) -> Option<(PathBuf, PathBuf)> {
    let text = std::str::from_utf8(script).ok()?;
    text.lines().find_map(|line| {
        let (binary, tail) = line.strip_prefix("if [[ -x ")?.split_once(" && -S ")?;
        let (socket, command) = tail.split_once(" ]] && ")?;
        if command != format!("{binary} --probe 2>/dev/null; then") {
            return None;
        }
        Some((literal_path(binary)?, literal_path(socket)?))
    })
}

pub(crate) fn read_optional(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::metadata(path) {
        Ok(metadata) if !metadata.is_file() => {
            return Err(format!("{} 不是普通配置文件，未修改", path.display()))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
        _ => {}
    }
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}
pub(crate) fn atomic_write(path: &Path, bytes: &[u8], mode: u32) -> Result<(), String> {
    let tmp = path.with_file_name(format!(".beluga-{}", uuid::Uuid::new_v4()));
    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(mode)
            .open(&tmp)?;
        file.set_permissions(fs::Permissions::from_mode(mode))?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&tmp, path)
    })()
    .map_err(|e: std::io::Error| e.to_string());
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
fn rollback(previous: &[(PathBuf, Option<Vec<u8>>, u32)], reason: String) -> String {
    let mut failed = Vec::new();
    for (path, bytes, mode) in previous.iter().rev() {
        let result = if let Some(bytes) = bytes {
            atomic_write(path, bytes, *mode)
        } else {
            fs::remove_file(path).map_err(|e| e.to_string())
        };
        if let Err(error) = result {
            failed.push(format!("{}：{error}", path.display()));
        }
    }
    if failed.is_empty() {
        reason
    } else {
        format!("{reason}；自动恢复未完成，请检查：{}", failed.join("；"))
    }
}
