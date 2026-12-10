use beluga::input::{binding_bytes, Binding, InputAction, InputRouter};
use beluga::integrations::application_data_dir;
use beluga::terminal_model::TerminalModel;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, size};
use parking_lot::Mutex;
use portable_pty::{native_pty_system, CommandBuilder, PtySize};
use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader, Read, Write},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    sync::Arc,
};

struct RawMode;
impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = std::io::stdout().write_all(b"\x1b[?1004l");
        let _ = std::io::stdout().flush();
        let _ = disable_raw_mode();
    }
}
fn send(socket: &Arc<Mutex<UnixStream>>, value: Value) {
    let _ = writeln!(socket.lock(), "{value}");
}
fn configured_bindings(p: &Value) -> Vec<Binding> {
    let enabled = p["interceptBoundKeystrokes"].as_bool() == Some(true);
    let global = p["interceptGlobalKeystrokes"].as_bool() == Some(true);
    let mut result = Vec::new();
    for action in p["actionList"]["actions"].as_array().into_iter().flatten() {
        let Some(identifier) = action["identifier"].as_str() else {
            continue;
        };
        if !enabled && !(global && matches!(identifier, "showAutocomplete" | "toggleAutocomplete"))
        {
            continue;
        }
        for binding in action["defaultBindings"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            if p["keybindingOverrides"]
                .get(format!("autocomplete.keybindings.{binding}"))
                .is_some()
            {
                continue;
            }
            if let Some(bytes) = binding_bytes(binding) {
                result.push(Binding {
                    bytes,
                    action: identifier.into(),
                });
            }
        }
    }
    if enabled {
        for (key, value) in p["keybindingOverrides"].as_object().into_iter().flatten() {
            let Some(binding) = key.strip_prefix("autocomplete.keybindings.") else {
                continue;
            };
            let Some(action) = value.as_str().filter(|action| *action != "ignore") else {
                continue;
            };
            if let Some(bytes) = binding_bytes(binding) {
                result.push(Binding {
                    bytes,
                    action: action.into(),
                });
            }
        }
    }
    if global && !enabled && p["onlyShowOnTab"].as_bool() == Some(true) {
        result.push(Binding {
            bytes: vec![9],
            action: "showAutocomplete".into(),
        });
    }
    result
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args_os()
        .next()
        .as_deref()
        .and_then(|arg| Path::new(arg).file_name())
        .is_some_and(|name| name == "beluga")
    {
        std::process::exit(i32::from(beluga::cli::run()));
    }
    if std::env::args().any(|arg| arg == "--probe") {
        let home = PathBuf::from(std::env::var_os("HOME").ok_or("缺少 HOME")?);
        UnixStream::connect(application_data_dir(&home).join("broker.sock"))?;
        return Ok(());
    }
    if std::env::args().any(|arg| arg == "--help") {
        println!("Beluga 本地 zsh 集成：支持 Terminal.app、iTerm2、Ghostty 和 Rex。可在应用的终端集成面板安装自动接入支持。");
        return Ok(());
    }
    if std::env::args().any(|arg| arg == "--context") {
        let mut aliases = String::new();
        std::io::stdin().read_to_string(&mut aliases)?;
        let home = PathBuf::from(std::env::var_os("HOME").ok_or("缺少 HOME")?);
        let dir = application_data_dir(&home);
        let mut socket = UnixStream::connect(dir.join("broker.sock"))?;
        writeln!(
            socket,
            "{}",
            json!({"kind":"context","sessionId":std::env::var("BELUGA_SESSION_ID")?,"exitCode":std::env::args().nth(2).and_then(|v|v.parse::<i32>().ok()),"context":{"alias":aliases,"environmentVariables":std::env::vars().map(|(key,value)|json!({"key":key,"value":value})).collect::<Vec<_>>()}})
        )?;
        return Ok(());
    }
    let home = PathBuf::from(std::env::var_os("HOME").ok_or("缺少 HOME")?);
    let dir = application_data_dir(&home);
    let stream = UnixStream::connect(dir.join("broker.sock"))
        .map_err(|e| format!("请先启动 Beluga：{e}"))?;
    let socket = Arc::new(Mutex::new(stream.try_clone()?));
    let id = uuid::Uuid::new_v4().to_string();
    let zdot = dir.join("sessions").join(&id);
    std::fs::create_dir_all(&zdot)?;
    let original = std::env::var_os("ZDOTDIR")
        .map(PathBuf::from)
        .unwrap_or(home.clone());
    for name in [".zshenv", ".zprofile", ".zlogin"] {
        let initial = if name == ".zshenv" {
            "export BELUGA_USER_ZDOTDIR=\"$BELUGA_ORIGINAL_ZDOTDIR\"\n"
        } else {
            ""
        };
        let finish = if name == ".zlogin" {
            "export ZDOTDIR=\"$BELUGA_USER_ZDOTDIR\"\n"
        } else {
            "export ZDOTDIR=\"$BELUGA_INTEGRATION_ZDOTDIR\"\n"
        };
        std::fs::write(zdot.join(name), format!("{initial}export ZDOTDIR=\"$BELUGA_USER_ZDOTDIR\"\n[[ -r \"$BELUGA_USER_ZDOTDIR/{name}\" ]] && source \"$BELUGA_USER_ZDOTDIR/{name}\"\nexport BELUGA_USER_ZDOTDIR=\"${{ZDOTDIR:-$HOME}}\"\n{finish}"))?;
    }
    std::fs::write(
        zdot.join(".zshrc"),
        include_str!("../../shell/integration.zsh"),
    )?;
    let (cols, rows) = size().unwrap_or((80, 24));
    let pair = native_pty_system().openpty(PtySize {
        rows,
        cols,
        pixel_width: 0,
        pixel_height: 0,
    })?;
    let mut command = CommandBuilder::new("/bin/zsh");
    command.arg("-l");
    command.arg("-i");
    command.env("ZDOTDIR", &zdot);
    command.env("BELUGA_INTEGRATION_ZDOTDIR", &zdot);
    command.env("BELUGA_ACTIVE", "1");
    command.env("BELUGA_ORIGINAL_ZDOTDIR", original);
    command.env("BELUGA_SESSION_ID", &id);
    command.env("BELUGA_BIN", std::env::current_exe()?);
    command.env("Q_TERM_DISABLED", "1");
    command.env("TERM", "xterm-256color");
    let mut child = pair.slave.spawn_command(command)?;
    drop(pair.slave);
    let master = Arc::new(Mutex::new(pair.master));
    let writer = Arc::new(Mutex::new(master.lock().take_writer()?));
    let mut reader = master.lock().try_clone_reader()?;
    let model = Arc::new(Mutex::new(TerminalModel::new(&id, cols, rows)));
    let properties = Arc::new(Mutex::new(json!({})));
    let context = Arc::new(Mutex::new(
        json!({"sessionId":id,"shellPath":"/bin/zsh","processName":"zsh","terminal":std::env::var("TERM_PROGRAM").unwrap_or_default(),"currentWorkingDirectory":std::env::current_dir()?.to_string_lossy(),"environmentVariables":std::env::vars().filter(|(k,_)|["PATH","HOME","SHELL","LANG","TERM"].contains(&k.as_str())).map(|(key,value)|json!({"key":key,"value":value})).collect::<Vec<_>>()}),
    ));
    enable_raw_mode()?;
    let _raw = RawMode;
    print!("\x1b[?1004h");
    std::io::stdout().flush()?;
    {
        let model = model.clone();
        let socket = socket.clone();
        let id = id.clone();
        let context = context.clone();
        std::thread::spawn(move || {
            let mut buffer = [0u8; 8192];
            let mut stdout = std::io::stdout();
            let mut previous = None;
            let mut previous_command = String::new();
            while let Ok(count) = reader.read(&mut buffer) {
                if count == 0 {
                    break;
                }
                let _ = stdout.write_all(&buffer[..count]);
                let _ = stdout.flush();
                let current = {
                    let mut m = model.lock();
                    m.feed(&buffer[..count]);
                    m.snapshot()
                };
                if current != previous {
                    if let Some(snapshot) = &current {
                        if previous.is_none() {
                            let _ = stdout.write_all(b"\x1b[?1004h");
                            let _ = stdout.flush();
                        }
                        if let Some(cwd) = &snapshot.cwd {
                            context.lock()["currentWorkingDirectory"] = json!(cwd);
                        }
                        previous_command = snapshot.buffer.clone();
                        send(
                            &socket,
                            json!({"kind":"buffer","sessionId":id,"buffer":snapshot.buffer,"cursor":snapshot.cursor,"grid":snapshot.grid,"context":*context.lock()}),
                        );
                    } else {
                        send(&socket, json!({"kind":"running","sessionId":id}));
                        if !previous_command.trim().is_empty() {
                            send(
                                &socket,
                                json!({"kind":"history","sessionId":id,"command":previous_command,"cwd":context.lock()["currentWorkingDirectory"]}),
                            );
                        }
                    }
                    previous = current;
                }
            }
        });
    }
    {
        let model = model.clone();
        let writer = writer.clone();
        let properties = properties.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                let Ok(value) = serde_json::from_str::<Value>(&line) else {
                    break;
                };
                match value["kind"].as_str() {
                    Some("passthrough") => {
                        let bytes = value["bytes"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|v| v.as_u64().and_then(|n| u8::try_from(n).ok()))
                            .collect::<Vec<_>>();
                        let _ = writer.lock().write_all(&bytes);
                    }
                    Some("insert") => {
                        let snapshot = model.lock().snapshot();
                        if let Some(snapshot) = snapshot {
                            if value["expectedBuffer"]
                                .as_str()
                                .is_some_and(|expected| expected != snapshot.buffer)
                            {
                                continue;
                            }
                            if let Some(text) = value["text"].as_str() {
                                let _ = writer.lock().write_all(text.as_bytes());
                            }
                        }
                    }
                    Some("intercept") => {
                        *properties.lock() = value["value"].clone();
                    }
                    _ => {}
                }
            }
            *properties.lock() = json!({});
        });
    }
    {
        let master = master.clone();
        let model = model.clone();
        let properties = properties.clone();
        let writer = writer.clone();
        let socket = socket.clone();
        let context = context.clone();
        let id = id.clone();
        std::thread::spawn(move || {
            let mut router = InputRouter::default();
            let mut input = std::io::stdin();
            let mut buffer = [0u8; 8192];
            let mut dimensions = (cols, rows);
            loop {
                let bindings = configured_bindings(&properties.lock());
                let mut poll = libc::pollfd {
                    fd: libc::STDIN_FILENO,
                    events: libc::POLLIN,
                    revents: 0,
                };
                let ready = unsafe { libc::poll(&mut poll, 1, 30) };
                let events = if ready > 0 && poll.revents & libc::POLLIN != 0 {
                    match input.read(&mut buffer) {
                        Ok(0) => break,
                        Ok(count) => router.route(&buffer[..count], &bindings),
                        Err(_) => break,
                    }
                } else {
                    router.flush(&bindings)
                };
                for event in events {
                    match event {
                        InputAction::Focus(focused) => {
                            send(
                                &socket,
                                json!({"kind":"focus","sessionId":id,"focused":focused}),
                            );
                            if model.lock().focus_reporting() {
                                let _ = writer.lock().write_all(if focused {
                                    b"\x1b[I"
                                } else {
                                    b"\x1b[O"
                                });
                            }
                        }
                        InputAction::Forward(bytes) => {
                            if writer.lock().write_all(&bytes).is_err() {
                                return;
                            }
                        }
                        InputAction::Action(action, bytes) => send(
                            &socket,
                            json!({"kind":"key","sessionId":id,"action":action,"bytes":bytes,"keypress":{"appleKeyCode":if bytes==b"\t" {48} else {0}},"context":*context.lock()}),
                        ),
                    }
                }
                if let Ok((cols, rows)) = size() {
                    if (cols, rows) != dimensions {
                        dimensions = (cols, rows);
                        let _ = master.lock().resize(PtySize {
                            rows,
                            cols,
                            pixel_width: 0,
                            pixel_height: 0,
                        });
                        model.lock().resize(cols, rows);
                    }
                }
            }
        });
    }
    let status = child.wait()?;
    disable_raw_mode()?;
    let _ = std::fs::remove_dir_all(zdot);
    if !status.success() {
        std::process::exit(status.exit_code() as i32);
    }
    Ok(())
}
