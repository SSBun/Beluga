use beluga::input::{binding_bytes, Binding, InputAction, InputRouter};
#[path = "beluga-term/history.rs"]
mod history;
#[path = "beluga-term/connection.rs"]
mod connection;
#[path = "beluga-term/rex.rs"]
mod rex;
#[path = "beluga-term/echo.rs"]
mod echo;
use connection::Connection;
use beluga::input_safety::{connect_bounded, wait_ready, BoundedSocket, Notifications, PtyInput, PtyQueue, IO_BUDGET};
use beluga::terminal_guard::TtyGuardian;
use beluga::integrations::application_data_dir;
use beluga::terminal_model::TerminalModel;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, size};
use parking_lot::Mutex;
use portable_pty::{native_pty_system, CommandBuilder, PtySize};
use serde_json::{json, Value};
use std::{
    io::{Read, Write, IsTerminal},
    path::{Path, PathBuf},
    os::unix::process::CommandExt,
    sync::{Arc, atomic::{AtomicBool, Ordering}},
    time::{Duration, Instant},
};

struct RawMode { _guardian: TtyGuardian }
impl Drop for RawMode {
    fn drop(&mut self) { let _ = disable_raw_mode(); }
}
struct InputClosed(Arc<AtomicBool>);
impl Drop for InputClosed {
    fn drop(&mut self) { self.0.store(true, Ordering::Release); }
}
fn configured_bindings(p: &Value) -> Vec<Binding> {
    let enabled = p["interceptBoundKeystrokes"].as_bool() == Some(true);
    let global = p["interceptGlobalKeystrokes"].as_bool() == Some(true);
    let accept_tab = p["acceptKey"].as_str() == Some("tab");
    let mut result = Vec::new();
    for action in p["actionList"]["actions"].as_array().into_iter().flatten() {
        let Some(identifier) = action["identifier"].as_str() else {
            continue;
        };
        if !enabled && !(global && matches!(identifier, "showAutocomplete" | "toggleAutocomplete"))
        {
            continue;
        }
        let defaults: Vec<&str> = action["defaultBindings"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let mut bindings = Vec::new();
        for binding in defaults {
            let adjusted = if accept_tab {
                match (identifier, binding) {
                    ("insertSelected", "enter") => Some("tab"),
                    ("insertCommonPrefix", "tab") => None,
                    (_, binding) => Some(binding),
                }
            } else {
                Some(binding)
            };
            if let Some(binding) = adjusted {
                if !bindings.contains(&binding) {
                    bindings.push(binding);
                }
            }
        }
        if accept_tab && identifier == "hideAutocomplete" && !bindings.contains(&"enter") {
            bindings.push("enter");
        }
        for binding in bindings {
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
fn regular_shell(error: &dyn std::fmt::Display) -> std::io::Error {
    eprintln!("Beluga input protection unavailable; continuing with a regular shell: {error}");
    std::process::Command::new("/bin/zsh").args(["-l", "-i"])
        .env("BELUGA_ACTIVE", "1").env("Q_TERM_DISABLED", "1").exec()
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
    if std::env::args().any(|arg| arg == "--process-guard") {
        use std::os::unix::process::ExitStatusExt;
        let status = beluga::process_guard::watch_parent()?;
        if let Some(code) = status.code() { std::process::exit(code); }
        // Report signal termination without crashing the supervisor itself or
        // producing an additional macOS crash report/dialog for Beluga.
        std::process::exit(status.signal().map(|signal| 128 + signal).unwrap_or(1));
    }
    if std::env::args().any(|arg| arg == "--tty-guard") {
        return Ok(beluga::terminal_guard::watch_parent()?);
    }
    if std::env::args().any(|arg| arg == "--probe") {
        let home = PathBuf::from(std::env::var_os("HOME").ok_or("缺少 HOME")?);
        connect_bounded(&application_data_dir(&home).join("broker.sock"), IO_BUDGET)?;
        return Ok(());
    }
    if std::env::args().any(|arg| arg == "--help") {
        println!("Beluga 本地 zsh 集成：支持 Terminal.app、iTerm2、Ghostty、Kaku 和 Rex。可在应用的终端集成面板安装自动接入支持。");
        return Ok(());
    }
    match std::env::args().nth(1).as_deref() {
        Some("--history-search") => return history::run(false),
        Some("--palette") => return history::run(true),
        _ => (),
    }
    let prediction = std::env::args().nth(1).as_deref() == Some("--prediction");
    if prediction || std::env::args().any(|arg| arg == "--context") {
        let mut aliases = String::new();
        if !prediction { std::io::stdin().read_to_string(&mut aliases)?; }
        let home = PathBuf::from(std::env::var_os("HOME").ok_or("缺少 HOME")?);
        let dir = application_data_dir(&home);
        let stream = connect_bounded(&dir.join("broker.sock"), IO_BUDGET)?;
        stream.set_read_timeout(Some(IO_BUDGET))?;
        let socket = BoundedSocket::new(stream.try_clone()?);
        let session = std::env::var("BELUGA_SESSION_ID")?;
        let previous = std::env::args().nth(5);
        let cwd = std::env::current_dir().ok();
        if prediction {
            socket.send(&json!({"kind":"prediction","sessionId":session,"started":std::env::args().nth(2),"predictionCwd":cwd}))?;
        } else {
            socket.send(&json!({
                "kind":"context", "sessionId":session, "previous":previous, "predictionCwd":cwd,
                "feedback":std::env::args().nth(6).and_then(|v|v.parse::<i8>().ok()),
                "started":std::env::args().nth(3),
                "durationMs":std::env::args().nth(4).and_then(|v|v.parse::<u64>().ok()),
                "exitCode":std::env::args().nth(2).and_then(|v|v.parse::<i32>().ok()),
                "context":{"alias":aliases,"environmentVariables":std::env::vars().map(|(key,value)|json!({"key":key,"value":value})).collect::<Vec<_>>()}
            }))?;
        }
        if prediction || previous.is_some() {
            if let Some(reply) = beluga::input_safety::read_message(&mut std::io::BufReader::new(stream))? {
                if let Some(cmd) = reply["command"].as_str().filter(|s| !s.chars().any(char::is_control)) {
                    print!("{cmd}");
                }
            }
        }
        return Ok(());
    }
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Err(regular_shell(&"terminal streams are not interactive").into());
    }
    let home = PathBuf::from(std::env::var_os("HOME").ok_or("缺少 HOME")?);
    let dir = application_data_dir(&home);
    let stream = match connect_bounded(&dir.join("broker.sock"), IO_BUDGET) {
        Ok(stream) => stream,
        Err(error) => return Err(regular_shell(&error).into()),
    };
    let socket = Arc::new(Connection::new(Notifications::new(stream.try_clone()?)));
    // Do not spawn the integrated shell or enable raw mode without a ready guardian.
    let guardian = match TtyGuardian::spawn() {
        Ok(guardian) => guardian,
        Err(error) => return Err(regular_shell(&error).into()),
    };
    let id = uuid::Uuid::new_v4().to_string();
    let zdot = dir.join("sessions").join(&id);
    std::fs::create_dir_all(&zdot)?;
    std::fs::set_permissions(&zdot, <std::fs::Permissions as std::os::unix::fs::PermissionsExt>::from_mode(0o700))?;
    std::fs::write(zdot.join("snippets.zsh"), include_str!("../../shell/snippets.zsh"))?;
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
    command.env("BELUGA_SSH_PANEL", "1");
    command.env("BELUGA_SESSION_ID", &id);
    let shortcuts = history::shortcuts(&dir);
    command.env("BELUGA_SEARCH_KEY", &shortcuts.history);
    command.env("BELUGA_PALETTE_KEY", &shortcuts.palette);
    command.env("BELUGA_PREDICTION_KEY", &shortcuts.prediction);
    command.env("BELUGA_BIN", std::env::current_exe()?);
    command.env("Q_TERM_DISABLED", "1");
    command.env("TERM", "xterm-256color");
    let mut child = pair.slave.spawn_command(command)?;
    drop(pair.slave);
    let master = Arc::new(Mutex::new(pair.master));
    let mut reader = master.lock().try_clone_reader()?;
    let master_fd = master.lock().as_raw_fd().ok_or("PTY descriptor unavailable")?;
    let writer = Arc::new(PtyQueue::new(PtyInput::from_master(master_fd)?));
    let model = Arc::new(Mutex::new(TerminalModel::new(&id, cols, rows)));
    let input_closed = Arc::new(AtomicBool::new(false));
    let context = Arc::new(Mutex::new(
        json!({"sessionId":id,"shellPath":"/bin/zsh","processName":"zsh","terminal":std::env::var("TERM_PROGRAM").unwrap_or_default(),"currentWorkingDirectory":std::env::current_dir()?.to_string_lossy(),"environmentVariables":std::env::vars().filter(|(k,_)|["PATH","HOME","SHELL","LANG","TERM"].contains(&k.as_str())).map(|(key,value)|json!({"key":key,"value":value})).collect::<Vec<_>>()}),
    ));
    enable_raw_mode()?;
    let raw = RawMode { _guardian: guardian };
    print!("\x1b[?1004h");
    std::io::stdout().flush()?;
    if std::env::var("TERM_PROGRAM").as_deref() == Ok("rex") {
        let socket = socket.clone();
        let id = id.clone();
        std::thread::spawn(move || {
            if let Some(focused) = rex::selected_pane() {
                socket.initial_focus(&id, focused);
            }
        });
    }
    {
        let model = model.clone();
        let socket = socket.clone();
        let id = id.clone();
        let context = context.clone();
        let input_closed = input_closed.clone();
        let field_marker = zdot.join("snippet-active");
        let search_marker = zdot.join("history-active");
        let started_file = zdot.join("history-start");
        let mut searching = false;
        std::thread::spawn(move || {
            let _closed = InputClosed(input_closed);
            let mut buffer = [0u8; 8192];
            let mut stdout = std::io::stdout();
            let mut previous = None;
            let mut remote = None;
            let mut previous_command = String::new();
            loop {
                let count = match reader.read(&mut buffer) {
                    Ok(0) => break,
                    Ok(count) => count,
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        let _ = wait_ready(master_fd, libc::POLLIN, Instant::now() + Duration::from_millis(100));
                        continue;
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => break,
                };
                let _ = stdout.write_all(&buffer[..count]);
                let _ = stdout.flush();
                let revision = socket.input_revision();
                let (current, panel) = {
                    let mut m = model.lock();
                    m.feed(&buffer[..count]);
                    (m.snapshot(), m.remote_panel())
                };
                // The alternate screen belongs to the picker, never to command history.
                if search_marker.exists() {
                    if !searching {
                        socket.publish(json!({"kind":"running","sessionId":id}));
                        searching = true;
                    }
                    continue;
                }
                if searching {
                    previous = None;
                    previous_command.clear();
                    searching = false;
                }
                if current != previous {
                    if let Some(snapshot) = &current {
                        if previous.is_none() {
                            let _ = stdout.write_all(b"\x1b[?1004h");
                            let _ = stdout.flush();
                        }
                        if let Some(cwd) = &snapshot.cwd {
                            context.lock()["currentWorkingDirectory"] = json!(cwd);
                        }
                        socket.confirm_insertion(&id, &snapshot.buffer);
                        previous_command = snapshot.buffer.clone();
                        // ZLE owns editing until the final tab stop. Keep the panel hidden.
                        let editing = field_marker.metadata().is_ok_and(|m|m.len()>0);
                        let (buffer,cursor) = if editing { ("", 0) } else { (snapshot.buffer.as_str(),snapshot.cursor) };
                        socket.publish_buffer(
                            json!({"kind":"buffer","sessionId":id,"buffer":buffer,"cursor":cursor,"grid":snapshot.grid,"context":*context.lock(),"snippetReady":true}),
                            revision,
                        );
                    } else {
                        socket.publish(json!({"kind":"running","sessionId":id}));
                        if !previous_command.trim().is_empty() {
                            let started = std::fs::read_to_string(&started_file).ok();
                            socket.publish(json!({"kind":"history","sessionId":id,"command":previous_command,"started":started,"cwd":context.lock()["currentWorkingDirectory"]}));
                        }
                    }
                    previous = current;
                }
                if panel != remote {
                    remote = panel;
                    socket.publish(json!({"kind":"remotePanel","sessionId":id,"panel":remote}));
                }
            }
        });
    }
    {
        let model = model.clone();
        let writer = writer.clone();
        let socket = socket.clone();
        let stopped = input_closed.clone();
        let path = dir.join("broker.sock");
        let id = id.clone();
        std::thread::spawn(move || socket.run(stream, &path, &id, &model, &writer, &stopped));
    }
    {
        let field_marker = zdot.join("snippet-active");
        let search_marker = zdot.join("history-active");
        let shortcut_bytes: Vec<_> = shortcuts.keys().into_iter()
            .filter(|key| *key != "off" && (key.len() == 1 || key.starts_with('X')))
            .filter_map(|key| binding_bytes(&format!("ctrl+{}", &key[..1])))
            .collect();
        let master = master.clone();
        let model = model.clone();
        let writer = writer.clone();

        let socket = socket.clone();
        let context = context.clone();
        let id = id.clone();
        let input_closed = input_closed.clone();
        std::thread::spawn(move || {
            let _closed = InputClosed(input_closed);
            let mut router = InputRouter::default();
            let mut input = std::io::stdin();
            let mut buffer = [0u8; 8192];
            let mut dimensions = (cols, rows);
            let mut pending_write = Vec::new();
            loop {
                if !writer.alive() { return; }
                if !pending_write.is_empty() {
                    if socket.forward_input(&writer, &pending_write) { pending_write.clear(); }
                    else {
                        socket.revoke();
                        std::thread::sleep(Duration::from_millis(10));
                        continue;
                    }
                }
                let (generation, bindings) = socket.bindings();
                let mut poll = libc::pollfd {
                    fd: libc::STDIN_FILENO,
                    events: libc::POLLIN,
                    revents: 0,
                };
                let ready = unsafe { libc::poll(&mut poll, 1, 30) };
                if ready > 0 && poll.revents & (libc::POLLERR | libc::POLLHUP | libc::POLLNVAL) != 0 { break; }
                if ready < 0 && std::io::Error::last_os_error().kind() != std::io::ErrorKind::Interrupted { break; }
                let events = if ready > 0 && poll.revents & libc::POLLIN != 0 {
                    match input.read(&mut buffer) {
                        Ok(0) => break,
                        Ok(count) => {
                            let pasting = router.in_paste();
                            let events = router.route(&buffer[..count], &bindings);
                            match events.as_slice() {
                                [InputAction::Forward(bytes)] if !pasting && !router.in_paste() && bytes == &buffer[..count] => socket.note_input(bytes),
                                _ => socket.note_input(&[]),
                            }
                            events
                        }
                        Err(_) => break,
                    }
                } else {
                    router.flush(&bindings)
                };
                for event in events {
                    match event {
                        InputAction::Focus(focused) => {
                            socket.focus(&id, focused);
                            if model.try_lock_for(Duration::from_millis(5)).is_some_and(|model| model.focus_reporting()) {
                                pending_write.extend_from_slice(if focused { b"\x1b[I" } else { b"\x1b[O" });
                            }
                        }
                        InputAction::Forward(bytes) => pending_write.extend(bytes),
                        InputAction::Action(action, bytes) => {
                            if shortcut_bytes.contains(&bytes) || search_marker.exists()
                                || (action != "hideAutocomplete" && field_marker.metadata().is_ok_and(|m|m.len()>0))
                                || !socket.key(generation, router.prefix_delivery(),
                                json!({"kind":"key","sessionId":id,"action":action,"bytes":bytes,"keypress":{"appleKeyCode":if bytes==b"\t" {48} else {0}},"context":*context.lock()}),
                            ) {
                                router.binding_forwarded();
                                pending_write.extend(bytes);
                            }
                        },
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
    let status = loop {
        if let Some(status) = child.try_wait()? { break status; }
        if input_closed.load(Ordering::Acquire) {
            let _ = child.kill();
            return Err("Terminal input closed; restoring terminal modes".into());
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    input_closed.store(true, Ordering::Release);
    socket.close();
    drop(raw);
    let _ = std::fs::remove_dir_all(zdot);
    if !status.success() {
        std::process::exit(status.exit_code() as i32);
    }
    Ok(())
}
