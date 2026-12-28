//! Single-use, per-shell streamlocal forwarding endpoint. Never forward broker.sock.
use super::Store;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    fs::{self, Permissions},
    io::{self, BufRead, BufReader, Read, Write},
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
    },
    sync::{mpsc, LazyLock},
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

static REPLIES: LazyLock<Mutex<HashMap<String, mpsc::Sender<Value>>>> =
    LazyLock::new(Default::default);

pub(super) fn reply(value: &Value) {
    if let Some(sender) = value["id"]
        .as_str()
        .and_then(|id| REPLIES.lock().remove(id))
    {
        let _ = sender.send(value.clone());
    }
}

pub(super) fn open(app: &AppHandle, request: &Value) -> Option<Value> {
    let session = request["sessionId"].as_str()?.to_owned();
    let state = app.state::<Store>();
    if !state.enabled() {
        return None;
    }
    // Each new prompt replaces Session, revoking the previous channel even
    // when the next command runs in the same terminal with the same id.
    let channel = Uuid::new_v4();
    let zle = {
        let mut sessions = state.sessions.lock();
        let shell = sessions.get_mut(&session)?;
        shell.ssh_channel = Some(channel);
        request["zle"] == true && shell.context["zleRevision"].is_u64()
    };
    let extension = request["extension"].as_str().map(str::to_owned);
    let id = Uuid::new_v4().simple().to_string();
    let secret = Uuid::new_v4().simple().to_string();
    let result = json!({"endpoint":id,"key":secret,"zle":zle});
    let path = format!("/tmp/beluga-{id}.sock");
    let listener = UnixListener::bind(&path).ok()?;
    let app = app.clone();
    std::thread::spawn(move || {
        let accepted = (|| -> io::Result<UnixStream> {
            fs::set_permissions(&path, Permissions::from_mode(0o600))?;
            listener.set_nonblocking(true)?;
            let started = Instant::now();
            loop {
                match listener.accept() {
                    Ok((stream, _)) => return Ok(stream),
                    Err(e)
                        if e.kind() == io::ErrorKind::WouldBlock
                            && started.elapsed() < Duration::from_secs(180) =>
                    {
                        if !app
                            .state::<Store>()
                            .sessions
                            .lock()
                            .get(&session)
                            .is_some_and(|s| s.ssh_channel == Some(channel))
                        {
                            return Err(io::ErrorKind::Interrupted.into());
                        }
                        std::thread::sleep(Duration::from_millis(100))
                    }
                    Err(e) => return Err(e),
                }
            }
        })();
        drop(listener);
        let _ = fs::remove_file(path);
        if let Ok(stream) = accepted {
            let _ = serve(
                &app,
                stream,
                &session,
                channel,
                &secret,
                extension.as_deref(),
            );
            if zle {
                if let Some(shell) = app
                    .state::<Store>()
                    .sessions
                    .lock()
                    .get_mut(&session)
                    .filter(|s| s.ssh_channel == Some(channel))
                {
                    shell.remote_panel = None;
                }
            }
        }
    });
    Some(result)
}

fn line(reader: &mut BufReader<UnixStream>) -> io::Result<String> {
    let mut text = String::new();
    reader.take(768).read_line(&mut text)?;
    if text.pop() != Some('\n') {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(text)
}

fn serve(
    app: &AppHandle,
    mut stream: UnixStream,
    session: &str,
    channel: Uuid,
    secret: &str,
    extension: Option<&str>,
) -> io::Result<()> {
    // Darwin may inherit O_NONBLOCK from the polling listener.
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(1)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    if line(&mut reader)? != secret {
        return Ok(());
    }
    let state = app.state::<Store>();
    let current = || {
        state
            .sessions
            .lock()
            .get(session)
            .is_some_and(|s| s.running && s.ssh_channel == Some(channel))
    };
    while current() {
        match reader.fill_buf() {
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                continue
            }
            Err(e) => return Err(e),
            Ok([]) => break,
            Ok(_) => {}
        }
        let request = line(&mut reader)?;
        let Some((seq, path)) = request.split_once('|') else {
            return Ok(());
        };
        if seq == "panel" {
            let mut sessions = state.sessions.lock();
            let Some(shell) = sessions.get_mut(session).filter(|s| {
                s.running && s.ssh_channel == Some(channel) && s.context["zleRevision"].is_u64()
            }) else {
                return Ok(());
            };
            shell.remote_panel = super::valid_remote_panel(path).then(|| path.to_owned());
            continue;
        }
        if seq.parse::<u32>().is_err()
            || path.len() > 384
            || !path
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_.:@+- ".contains(&b))
        {
            return Ok(());
        }
        let words: Vec<_> = path.split_ascii_whitespace().collect();
        let Some(&command) = words.first() else {
            return Ok(());
        };
        if words.len() > 32 || !current() {
            return Ok(());
        }
        let id = format!("s{:016x}", Uuid::new_v4().as_u128() as u64);
        let mut source = "none";
        let mut names = Vec::new();
        if state.enabled() {
            let rule = extension
                .filter(|&allowed| allowed == command)
                .and_then(|_| state.extensions.ssh_rule(&state.dir, command));
            let (tx, rx) = mpsc::channel();
            REPLIES.lock().insert(id.clone(), tx);
            let _ = app.emit_to(
                "autocomplete",
                "ssh-spec",
                json!({"id":id,"sessionId":session,"words":words,"extension":rule}),
            );
            let response = rx
                .recv_timeout(Duration::from_secs(2))
                .unwrap_or(Value::Null);
            REPLIES.lock().remove(&id);
            source = match response["source"].as_str() {
                Some("folders") => "folders",
                Some("files") => "files",
                _ => "none",
            };
            if let Some(values) = response["names"].as_array() {
                for name in values.iter().filter_map(Value::as_str).take(512) {
                    if !name.is_empty()
                        && name.len() <= 90
                        && name
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"_./:@+-".contains(&b))
                    {
                        names.push(name.to_owned());
                    }
                }
            }
        }
        if !current() {
            break;
        }
        writeln!(stream, "{seq}|{id}|{source}|{}", names.join("|"))?;
        std::thread::sleep(Duration::from_millis(20));
    }
    Ok(())
}
