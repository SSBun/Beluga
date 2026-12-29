use crate::input_safety::{read_message, leased_intercepts, frontend_lease_fresh, BoundedSocket};
use crate::geometry::{place_panel, Rect};
use crate::integrations::application_data_dir;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    io::BufReader,
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};
mod sync;
mod ssh_environment;
mod zle;
mod smart;
mod extensions;
mod snippets;
mod specs;
mod manual;
mod examples;
mod cli_help;
mod usage;
use tauri::{Emitter, Manager};

#[derive(Clone)]
struct Session {
    writer: Arc<BoundedSocket>,
    zle_revision: Option<u64>,
    context: Value,
    buffer: String,
    cursor: u64,
    running: bool,
    remote_panel: Option<String>,
    ssh_channel: Option<uuid::Uuid>,
    snippet_ready: bool,
    restored: bool,
    grid: Option<crate::terminal_model::CursorGrid>,
}
struct Store {
    usage: usage::Usage,
    extensions: extensions::Repository,
    snippets: snippets::Repository,
    history: Mutex<smart::History>,
    dir: PathBuf,
    sessions: Mutex<HashMap<String, Session>>,
    active: Mutex<Option<String>>,
    settings: Mutex<Value>,
    local: Mutex<Value>,
    candidate_ready: AtomicBool,
    panel_request: Mutex<Value>,
    intercept_request: Mutex<Value>,
    intercept_updated: Mutex<Option<Instant>>,
    shutting_down: AtomicBool,
    generators: crate::process_guard::GeneratorOwner,
    panel_visible: AtomicBool,
    contexts: Mutex<HashMap<String, Value>>,
    integration_lock: Mutex<()>,
    focused: Mutex<HashMap<String, bool>>,
}

impl Store {
    fn enabled(&self) -> bool {
        !self.shutting_down.load(Ordering::Acquire) && completion_enabled(&self.settings.lock())
    }
}

pub fn completion_enabled(settings: &Value) -> bool {
    if !settings.is_object() {
        return false;
    }
    match settings.get("completion.enabled") {
        None => true,
        Some(value) => value.as_bool().unwrap_or(false),
    }
}

pub fn disabled_intercepts(request: &Value) -> Value {
    let mut value = request
        .as_object()
        .cloned()
        .map(Value::Object)
        .unwrap_or(json!({}));
    value["interceptBoundKeystrokes"] = json!(false);
    value["interceptGlobalKeystrokes"] = json!(false);
    value
}

pub fn change_completion_setting(
    settings: &mut Value,
    path: &Path,
    enabled: bool,
) -> Result<(), String> {
    if !settings.is_object() {
        return Err("设置文件格式无效，无法保存补全开关".into());
    }
    let mut next = settings.clone();
    next["completion.enabled"] = json!(enabled);
    write_json(path.to_path_buf(), &next)?;
    *settings = next;
    Ok(())
}

fn notify(app: &tauri::AppHandle, kind: &str, value: Value) {
    let _ = app.emit_to(
        "autocomplete",
        "autocomplete-notification",
        json!({"kind":kind,"value":value}),
    );
}
pub(crate) fn data_dir() -> PathBuf {
    application_data_dir(Path::new(&std::env::var_os("HOME").expect("HOME is required")))
}
fn read_json(path: PathBuf) -> Value {
    std::fs::read(path)
        .ok()
        .and_then(|s| serde_json::from_slice(&s).ok())
        .unwrap_or(json!({}))
}
fn write_json(path: PathBuf, value: &Value) -> Result<(), String> {
    let tmp = path.with_extension("tmp");
    std::fs::write(
        &tmp,
        serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
        .map_err(|e| e.to_string())?;
    std::fs::rename(tmp, path).map_err(|e| e.to_string())
}
fn send(session: &Session, value: Value) -> Result<(), String> {
    if let Some(revision) = session.zle_revision {
        return zle::send(session, revision, &value);
    }
    session.writer.send(&value).map_err(|error| error.to_string())
}

fn release_input(state: &Store) {
    state.shutting_down.store(true, Ordering::Release);
    state.generators.stop();
    state.panel_visible.store(false, Ordering::Release);
    if let Some(mut intercept) = state.intercept_request.try_lock() { *intercept = json!({}); }
    if let Some(sessions) = state.sessions.try_lock() {
        for session in sessions.values() { session.writer.close(); }
    }
}

fn broker(app: tauri::AppHandle, listener: UnixListener) {
    let focus_revision = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let trace = std::env::var_os("BELUGA_COMPLETION_TRACE").is_some();
    // Reconnects reuse a session ID. Serialize registration, dispatch and cleanup
    // for that ID only. Accept order wins even if the older reader runs late.
    let owners = Arc::new(Mutex::new(HashMap::<String, std::sync::Weak<Mutex<usize>>>::new()));
    for (index, incoming) in listener.incoming().enumerate() {
        let generation = index + 1;
        let owners = owners.clone();
        let focus_revision = focus_revision.clone();
        let Ok(stream) = incoming else { break };
        let app = app.clone();
        std::thread::spawn(move || {
            let Ok(writer) = stream.try_clone() else {
                return;
            };
            let writer = Arc::new(BoundedSocket::new(writer));
            let mut reader = BufReader::new(stream);
            let mut session_id: Option<String> = None;
            let mut owner: Option<Arc<Mutex<usize>>> = None;
            let mut registered = false;
            let mut probe: Option<(Instant, u64, u64)> = None;
            let mut probe_id = 0u64;
            let mut last_probe: Option<Instant> = None;
            while let Ok(Some(mut value)) = read_message(&mut reader) {
                if session_id.is_none() && value["kind"] == "zleProbe" {
                    let caret = value["auto"] == true && value["program"].as_str()
                        .is_some_and(|program| crate::platform::caret_for(program, None).is_some());
                    let _ = writer.send(&json!({"zle":1,"caret":caret}));
                    break;
                }
                zle::normalize(&mut value);
                if session_id.is_none() && value["kind"].as_str() == Some(crate::service_status::STATUS_REQUEST) {
                    let response = crate::service_status::BrokerReply::ServiceStatus {
                        terminal_helper: terminal_binary(&app).ok(),
                        accessibility: crate::platform::trusted(),
                    };
                    if let Ok(message) = serde_json::to_value(&response) {
                        let _ = writer.send(&message);
                    }
                    break;
                }
                if session_id.is_none() && value["kind"] == "sshOpen" {
                    let reply = ssh_environment::open(&app, &value).unwrap_or(Value::Null);
                    let _ = writer.send(&reply);
                    break;
                }
                if session_id.is_none() && value["kind"] == "historySearch" {
                    let mut reply = smart::search::request(&app, &value)
                        .unwrap_or_else(|_| json!({"error":"unavailable"}));
                    let language = get_app_language(app.clone());
                    if value["language"] != language {
                        if let Ok(mut labels) = crate::language::catalog(&language) {
                            if let Some(entries) = labels.as_object_mut() {
                                entries.retain(|key, _| key.starts_with("historyPicker"));
                            }
                            reply["labels"] = labels;
                            reply["language"] = json!(language);
                        }
                    }
                    let _ = writer.send(&reply);
                    break;
                }
                let Some(id) = value["sessionId"].as_str() else {
                    break;
                };
                if session_id.as_deref().is_some_and(|old| old != id) {
                    break;
                }
                session_id = Some(id.into());
                let state = app.state::<Store>();
                if owner.is_none() && matches!(value["kind"].as_str(), Some("focus" | "buffer")) {
                    let mut registry = owners.lock();
                    registry.retain(|_, entry| entry.strong_count() != 0);
                    let entry = registry.entry(id.to_owned()).or_default();
                    let slot = entry.upgrade().unwrap_or_default();
                    *entry = Arc::downgrade(&slot);
                    owner = Some(slot);
                }
                let mut ownership = owner.as_ref().map(|slot| slot.lock());
                if let Some(current) = ownership.as_deref_mut() {
                    if *current > generation { break; }
                    if *current != generation {
                        if *current != 0 {
                            // A new focus frame may precede its restored buffer. Never
                            // replay or send an insertion through the obsolete writer.
                            if let Some(old) = state.sessions.lock().remove(id) {
                                old.writer.close();
                            }
                            state.focused.lock().remove(id);
                            state.active.lock().take_if(|active| active == id);
                        }
                        *current = generation;
                    }
                }
                match value["kind"].as_str() {
                    Some("inserted") => state.usage.confirm(id, &value),
                    Some("buffer") => {
                        registered = true;
                        let mut context = value["context"].clone();
                        // Keep the edit guard out of the strict protobuf ShellContext,
                        // including when replaying this session after a focus change.
                        let zle_revision = context.as_object_mut()
                            .and_then(|fields| fields.remove("zleRevision"))
                            .and_then(|revision| revision.as_u64());
                        if let Some(extra) = state.contexts.lock().get(id) {
                            if let (Some(base), Some(extra)) =
                                (context.as_object_mut(), extra.as_object())
                            {
                                base.extend(extra.clone());
                            }
                        }
                        let replay = value["restored"] == true;
                        let buffer = value["buffer"].as_str().unwrap_or("").to_owned();
                        let already_active = state.active.lock().as_deref() == Some(id);
                        let mut sessions = state.sessions.lock();
                        let previous = sessions.get(id);
                        // A pane without a focus report waits for a live edit. Its first
                        // edit still carries the full prompt into a fresh frontend.
                        let restored = replay || (!already_active && previous.is_some_and(|s| s.restored && !s.running));
                        let changed = previous.is_none_or(|old| {
                            old.context["currentWorkingDirectory"]
                                != context["currentWorkingDirectory"]
                        });
                        sessions.insert(
                            id.into(),
                            Session {
                                writer: writer.clone(),
                                zle_revision,
                                context: context.clone(),
                                buffer: buffer.clone(),
                                cursor: value["cursor"].as_u64().unwrap_or(0),
                                running: false,
                                remote_panel: None,
                                ssh_channel: None,
                                snippet_ready: value["snippetReady"] == true,
                                restored,
                                grid: serde_json::from_value(value["grid"].clone()).ok(),
                            },
                        );
                        let same_terminal = sessions.values()
                            .filter(|s| s.context["terminal"] == context["terminal"])
                            .count();
                        drop(sessions);
                        let focus_report = state.focused.lock().get(id).copied();
                        // Only the single-session fallback may claim focus from a buffer.
                        // A late edit from an explicitly focused pane must not reclaim it.
                        let is_active = if focus_report == Some(false) {
                            false
                        } else if state.active.lock().as_deref() == Some(id) {
                            true
                        } else if focus_report.is_none() && !replay && same_terminal == 1
                            && crate::platform::focused_terminal_program() == context["terminal"].as_str()
                        {
                            *state.active.lock() = Some(id.into());
                            true
                        } else {
                            false
                        };
                        let typed = !replay && value["typedEcho"] == true;
                        if trace && !buffer.is_empty() {
                            let reason = if !state.enabled() { "disabled" } else if !is_active { "no-focus" } else { "forwarded" };
                            eprintln!("Beluga completion: {reason} focus={focus_report:?} typed_echo={typed} restored={restored}");
                        }
                        // A buffer alone cannot claim focus. Ask Rex off the input path,
                        // and only when no other pane owns the broker's focus.
                        if !is_active && typed && state.enabled() && context["terminal"] == "rex"
                            && last_probe.is_none_or(|t| t.elapsed() >= Duration::from_secs(1))
                            && state.active.lock().is_none()
                        {
                            if let Some(epoch) = value["focusEpoch"].as_u64() {
                                let now = Instant::now();
                                last_probe = Some(now);
                                probe = Some((now, epoch, focus_revision.load(Ordering::SeqCst)));
                                probe_id = probe_id.wrapping_add(1);
                                let _ = writer.send(&json!({"kind":"probeRexFocus","epoch":epoch,"probeId":probe_id}));
                            }
                        }
                        if changed && state.enabled() && is_active {
                            notify(
                                &app,
                                "processChangeNotification",
                                json!({"sessionId":id,"newProcess":{"executable":"/bin/zsh","directory":context["currentWorkingDirectory"]}}),
                            );
                            notify(
                                &app,
                                "shellPromptReturnedNotification",
                                json!({"sessionId":id,"shell":{"executable":"/bin/zsh","directory":context["currentWorkingDirectory"]}}),
                            );
                        }
                        if state.enabled() && is_active {
                            notify(
                                &app,
                                "editBufferNotification",
                                json!({"sessionId":id,"buffer":buffer,"cursor":value["cursor"],"context":context,"restored":restored,"typedEcho":typed}),
                            );
                        }
                        let _ = app.emit_to("main", "sessions-changed", ());
                    }
                    Some("rexFocused") => {
                        if value["probeId"].as_u64() != Some(probe_id) { continue; }
                        let Some((start, epoch, revision)) = probe.take() else { continue; };
                        if value["epoch"].as_u64() != Some(epoch) || !state.enabled()
                            || crate::platform::focused_terminal_program() != Some("rex")
                            || !state.sessions.lock().get(id).is_some_and(|s| !s.running && !s.buffer.is_empty() && s.context["terminal"] == "rex" && Arc::ptr_eq(&s.writer, &writer))
                        { continue; }
                        {
                            let mut active = state.active.lock();
                            if active.is_some() || start.elapsed() > Duration::from_millis(500)
                                || focus_revision.compare_exchange(revision, revision.wrapping_add(1), Ordering::SeqCst, Ordering::SeqCst).is_err()
                            { continue; }
                            state.focused.lock().insert(id.into(), true);
                            *active = Some(id.into());
                        }
                        let _ = writer.send(&json!({"kind":"rexFocusAccepted","epoch":epoch}));
                        if trace { eprintln!("Beluga completion: recovered Rex focus"); }
                        replay_current_buffer(&app, true);
                    }
                    Some("focus") => {
                        probe = None;
                        focus_revision.fetch_add(1, Ordering::SeqCst);
                        registered = true;
                        let focused = value["focused"].as_bool() == Some(true);
                        state.focused.lock().insert(id.into(), focused);
                        if !focused {
                            let session = state.sessions.lock().get(id).cloned();
                            if let Some(session) = session { let _ = send(&session, json!({"kind":"intercept","value":disabled_intercepts(&json!({}))})); }
                        }
                        if focused {
                            let previous = state.active.lock().replace(id.into());
                            replay_current_buffer(&app, previous.as_deref() != Some(id));
                        } else if state.active.lock().take_if(|active| active == id).is_some() {
                            state.panel_visible.store(false, Ordering::SeqCst);
                            if let Some(panel) = app.get_webview_window("autocomplete") {
                                let _ = panel.hide();
                            }
                        }
                    }
                    Some("prediction") if !registered => {
                        let command = value["started"].as_str().and_then(|started| {
                            smart::prediction::suggest(&state, id, started, value["predictionCwd"].as_str())
                        });
                        let _ = writer.send(&json!({"command":command}));
                        break;
                    }
                    Some("context") => {
                        state
                            .contexts
                            .lock()
                            .insert(id.into(), value["context"].clone());
                        if let Some(code) = value["exitCode"].as_i64() {
                            if let Ok(db) =
                                rusqlite::Connection::open(state.dir.join("history.sqlite"))
                            {
                                let started = value["started"].as_str().filter(|s| !s.is_empty());
                                let duration = started.and_then(|_| value["durationMs"].as_i64());
                                let enabled = state.enabled();
                                let history = state.history.lock();
                                let previous = value["previous"].as_str().filter(|_| enabled && started.is_some() && history.predicts());
                                let feedback = previous.and_then(|_| value["feedback"].as_i64()).filter(|v| matches!(v, -1 | 1));
                                let _ = db.execute(
                                    "UPDATE history SET exit_code=?1, duration_ms=?4, prediction_prev=?5, prediction_feedback=?6 WHERE rowid=(
                                        SELECT max(rowid) FROM history WHERE session_id=?2
                                        AND exit_code IS NULL AND execution_start IS ?3)",
                                    rusqlite::params![code, id, started, duration, previous, feedback],
                                );
                            }
                        }
                        if let Some(session) = state.sessions.lock().get_mut(id) {
                            if let (Some(base), Some(extra)) = (
                                session.context.as_object_mut(),
                                value["context"].as_object(),
                            ) {
                                base.extend(extra.clone());
                            }
                        }
                        if value["previous"].is_string() {
                            let command = value["started"].as_str().and_then(|started| {
                                smart::prediction::suggest(&state, id, started, value["predictionCwd"].as_str())
                            });
                            let _ = writer.send(&json!({"command":command}));
                        }
                    }
                    Some("remotePanel") => {
                        // The session stays running: no local parser, history or input lease.
                        let mut sessions = state.sessions.lock();
                        if let Some(session) = sessions.get_mut(id).filter(|s| s.running && Arc::ptr_eq(&s.writer, &writer)) {
                            session.remote_panel = None;
                            if let Ok((frame, grid)) = serde_json::from_value::<(String, crate::terminal_model::CursorGrid)>(value["panel"].clone()) {
                                if valid_remote_panel(&frame) {
                                    session.grid = Some(grid);
                                    session.remote_panel = Some(frame);
                                }
                            }
                        }
                    }
                    Some("running") => {
                        probe = None;
                        if let Some(session) = state.sessions.lock().get_mut(id) {
                            session.remote_panel = None;
                            session.running = true;
                        }
                        let session = state.sessions.lock().get(id).cloned();
                        if let Some(session) = session { let _ = send(&session, json!({"kind":"intercept","value":disabled_intercepts(&json!({}))})); }
                        if state.active.lock().as_deref() != Some(id) {
                            continue;
                        }
                        state.panel_visible.store(false, Ordering::SeqCst);
                        *state.intercept_request.lock() = json!({});
                        if let Some(panel) = app.get_webview_window("autocomplete") {
                            let _ = panel.hide();
                        }
                    }
                    Some("key") => {
                        if state.enabled() && session_caret(&state, id).is_some() {
                            if let Some(prefix) = value["prefixId"].as_u64() {
                                let _ = writer.send(&json!({"kind":"prefixHandled","prefixId":prefix}));
                            }
                            notify(
                                &app,
                                "keybindingPressedNotification",
                                json!({"action":value["action"],"keypress":value["keypress"],"context":value["context"]}),
                            );
                        } else if let (Some(revision), Some(key)) = (value["zleRevision"].as_u64(), value["zleKey"].as_u64()) {
                            let _ = writer.send_frame(format!("pass|{revision}|{key}|\n").as_bytes(), crate::input_safety::IO_BUDGET);
                        } else {
                            let _ = writer.send(&json!({"kind":"passthrough","bytes":value["bytes"],"prefixId":value["prefixId"]}));
                        }
                    }
                    Some("history") => {
                        let _ = state.history.lock().record(&state.dir, id, &value);
                    }
                    _ => {}
                }
            }
            if let Some(id) = session_id.filter(|_| registered) {
                let Some(slot) = owner else { return; };
                let ownership = slot.lock();
                if *ownership != generation { return; }
                let state = app.state::<Store>();
                state.focused.lock().remove(&id);
                state.contexts.lock().remove(&id);
                state.sessions.lock().remove(&id);
                if state.active.lock().take_if(|active| active == &id).is_some() {
                    if let Some(panel) = app.get_webview_window("autocomplete") {
                        let _ = panel.hide();
                    }
                }
                let _ = app.emit_to("main", "sessions-changed", ());
            }
        });
    }
}

fn terminal_binary(_app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    crate::integrations::terminal_helper(&executable)
        .ok_or_else(|| "Terminal helper is missing. Rebuild the development helper or reinstall Beluga.".into())
}

fn ensure_main(window: &tauri::WebviewWindow) -> Result<(), String> {
    if window.label() == "main" {
        Ok(())
    } else {
        Err("该操作仅允许从主窗口调用".into())
    }
}

#[tauri::command]
async fn app_status(app: tauri::AppHandle) -> Value {
    let state = app.state::<Store>();
    let ssh = ssh_panel_enabled(&state.settings.lock());
    let documentation = state.settings.lock()["autocomplete.documentation"] != false;
    let accept_key = completion_accept_key(&state.settings.lock());
    let shell_mode = crate::integrations::shell_mode(&state.dir);
    json!({"shellMode":shell_mode,"ssh":ssh,"documentation":documentation,"acceptKey":accept_key,"home":std::env::var("HOME").unwrap_or_default(),"version":env!("CARGO_PKG_VERSION"),"enabled":state.enabled(),"terminalAvailable":terminal_binary(&app).is_ok(),"sessions":state.sessions.lock().iter().map(|(id,s)|json!({"id":id,"cwd":s.context["currentWorkingDirectory"],"terminal":s.context["terminal"],"running":s.running})).collect::<Vec<_>>(),"accessibility":crate::platform::trusted(),"candidateReady":state.candidate_ready.load(Ordering::SeqCst)})
}

pub(crate) fn auto_update(app: &tauri::AppHandle) -> bool {
    // Consent to check for updates is not consent to install them.
    app.state::<Store>().settings.lock()["updates.autoUpdate"] == true
}

pub(crate) fn save_auto_update(app: &tauri::AppHandle, enabled: bool) -> Result<(), String> {
    let state = app.state::<Store>();
    let mut settings = state.settings.lock();
    if !settings.is_object() {
        return Err("Invalid settings file; update preference was not saved".into());
    }
    let mut next = settings.clone();
    next["updates.autoUpdate"] = json!(enabled);
    write_json(state.dir.join("settings.json"), &next)?;
    *settings = next;
    Ok(())
}

fn completion_accept_key(settings: &Value) -> &'static str {
    if settings["autocomplete.acceptKey"].as_str() == Some("tab") {
        "tab"
    } else {
        "enter"
    }
}

#[tauri::command]
fn get_completion_scheme(app: tauri::AppHandle) -> String {
    let state = app.state::<Store>();
    let settings = state.settings.lock();
    if settings["autocomplete.scheme"].as_str() == Some("modern") {
        "modern".into()
    } else {
        "classic".into()
    }
}

#[tauri::command]
fn set_completion_scheme(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    scheme: String,
) -> Result<(), String> {
    ensure_main(&window)?;
    if !matches!(scheme.as_str(), "classic" | "modern") {
        return Err("Unsupported completion scheme".into());
    }
    save_panel_preference(&app, "autocomplete.scheme", json!(scheme))?;
    let _ = app.emit_to("main", "completion-scheme-changed", ());
    Ok(())
}

pub(crate) fn ssh_panel_enabled(settings: &Value) -> bool {
    settings["autocomplete.ssh"] != false
}

#[tauri::command]
fn set_shell_mode(window: tauri::WebviewWindow, state: tauri::State<'_, Store>, mode: String) -> Result<(), String> {
    ensure_main(&window)?;
    if !matches!(mode.as_str(), "pty" | "auto" | "zle") { return Err("Invalid shell mode".into()); }
    crate::integrations::atomic_write(&state.dir.join("shell-mode"), mode.as_bytes(), 0o600)
}

#[tauri::command]
fn set_ssh_panel(app: tauri::AppHandle, window: tauri::WebviewWindow, enabled: bool) -> Result<(), String> {
    ensure_main(&window)?;
    save_panel_preference(&app, "autocomplete.ssh", json!(enabled))
}

#[tauri::command]
fn set_completion_accept_key(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    key: String,
) -> Result<(), String> {
    ensure_main(&window)?;
    if !matches!(key.as_str(), "enter" | "tab") {
        return Err("Unsupported completion accept key".into());
    }
    save_panel_preference(&app, "autocomplete.acceptKey", json!(key))
}

#[tauri::command]
fn set_documentation_preview(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    enabled: bool,
) -> Result<(), String> {
    ensure_main(&window)?;
    save_panel_preference(&app, "autocomplete.documentation", json!(enabled))
}

fn save_panel_preference(app: &tauri::AppHandle, key: &str, value: Value) -> Result<(), String> {
    let state = app.state::<Store>();
    let mut settings = state.settings.lock();
    if !settings.is_object() {
        return Err("Invalid settings file; panel preference was not saved".into());
    }
    let mut next = settings.clone();
    next[key] = value;
    write_json(state.dir.join("settings.json"), &next)?;
    *settings = next;
    notify(app, "settingsChangedNotification", json!({"jsonBlob":settings.to_string()}));
    Ok(())
}

#[tauri::command]
fn get_app_language(app: tauri::AppHandle) -> String {
    app.state::<Store>().settings.lock()["ui.language"]
        .as_str()
        .filter(|language| crate::language::supported(language))
        .unwrap_or("en")
        .to_owned()
}

#[tauri::command]
async fn sync_app_menu(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    language: String,
) -> Result<(), String> {
    ensure_main(&window)?;
    let (tx, rx) = tokio::sync::oneshot::channel();
    let handle = app.clone();
    app.run_on_main_thread(move || {
        let _ = tx.send(crate::language::sync_menu(&handle, &language));
    })
    .map_err(|e| e.to_string())?;
    rx.await.map_err(|e| e.to_string())?
}

#[tauri::command]
fn set_app_language(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    language: String,
) -> Result<(), String> {
    ensure_main(&window)?;
    if !crate::language::supported(&language) {
        return Err("Unsupported application language".into());
    }
    let state = app.state::<Store>();
    {
        let mut settings = state.settings.lock();
        if !settings.is_object() {
            return Err("Invalid settings file; language was not saved".into());
        }
        let mut next = settings.clone();
        next["ui.language"] = json!(language);
        write_json(state.dir.join("settings.json"), &next)?;
        *settings = next;
    }
    // Persist before notifying: every window reads the same committed value.
    let _ = app.emit("app-language-changed", ());
    Ok(())
}

#[tauri::command]
fn set_completion_enabled(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    enabled: bool,
) -> Result<bool, String> {
    if window.label() != "main" && window.label() != crate::status_menu::LABEL {
        return Err("该操作仅允许从设置页或状态菜单调用".into());
    }
    let state = app.state::<Store>();
    {
        let mut settings = state.settings.lock();
        change_completion_setting(&mut settings, &state.dir.join("settings.json"), enabled)?;
        notify(
            &app,
            "settingsChangedNotification",
            json!({"jsonBlob":settings.to_string()}),
        );
    }
    if !enabled {
        *state.intercept_request.lock() = json!({});
        state.panel_visible.store(false, Ordering::SeqCst);
        if let Some(panel) = app.get_webview_window("autocomplete") {
            let _ = panel.hide();
        }
        let sessions = state.sessions.lock().values().cloned().collect::<Vec<_>>();
        for session in sessions {
            let _ = send(
                &session,
                json!({"kind":"intercept","value":disabled_intercepts(&json!({}))}),
            );
        }
        notify(
            &app,
            "editBufferNotification",
            json!({"buffer":"","cursor":0}),
        );
    } else {
        replay_current_buffer(&app, false);
    }
    for label in ["main", crate::status_menu::LABEL] {
        let _ = app.emit_to(label, "control-state-changed", ());
    }
    Ok(enabled)
}

#[tauri::command]
async fn open_accessibility_settings(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<bool, String> {
    if window.label() != "main" && window.label() != crate::permission_guide::LABEL {
        return Err("该操作仅允许从设置页或授权引导调用".into());
    }
    crate::permission_guide::open(app).await
}

#[tauri::command]
async fn open_project_repository(window: tauri::WebviewWindow) -> Result<(), String> {
    ensure_main(&window)?;
    let mut command = tokio::process::Command::new("/usr/bin/open");
    command.arg("https://github.com/SSBun/Beluga").kill_on_drop(true);
    let status = tokio::time::timeout(Duration::from_secs(5), command.status())
        .await
        .map_err(|_| "Opening the project repository timed out".to_owned())?
        .map_err(|error| format!("Unable to open the project repository: {error}"))?;
    if !status.success() { return Err("The system could not open the project repository".into()); }
    Ok(())
}

#[tauri::command]
fn reveal_current_application(window: tauri::WebviewWindow) -> Result<(), String> {
    if window.label() != "main" && window.label() != crate::permission_guide::LABEL {
        return Err("该操作仅允许从设置页或授权引导调用".into());
    }
    let bundle = crate::permission_guide::current_application()?;
    let status = std::process::Command::new("/usr/bin/open")
        .arg("-R")
        .arg(bundle)
        .status()
        .map_err(|e| format!("无法定位应用：{e}"))?;
    if !status.success() {
        return Err("Finder 未能定位当前应用".into());
    }
    Ok(())
}

fn integration_manager(
    app: &tauri::AppHandle,
) -> Result<crate::integrations::IntegrationManager, String> {
    let home = PathBuf::from(std::env::var_os("HOME").ok_or("缺少 HOME")?);
    Ok(crate::integrations::IntegrationManager::new(
        home,
        terminal_binary(app)?,
    ))
}

#[tauri::command]
async fn terminal_status(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<Vec<Value>, String> {
    ensure_main(&window)?;
    tauri::async_runtime::spawn_blocking(move || integration_status(&app))
        .await
        .map_err(|e| e.to_string())
}

fn integration_status(app: &tauri::AppHandle) -> Vec<Value> {
    let state = app.state::<Store>();
    let _guard = state.integration_lock.lock();
    let manager = integration_manager(app).and_then(|manager| {
        manager.refresh_application_path()?;
        Ok(manager)
    });
    crate::integrations::Terminal::ALL.into_iter().map(|terminal| {
        let path = crate::platform::application_path(terminal.bundle()).filter(|p| p.is_dir());
        let result = manager.as_ref().map_err(Clone::clone).and_then(|manager| manager.installed(terminal));
        json!({"id":terminal.id(),"name":terminal.name(),"program":terminal.program(),"appInstalled":path.is_some(),"appPath":path,"integrated":result.as_ref().copied().unwrap_or(false),"error":result.err()})
    }).collect()
}

#[tauri::command]
async fn configure_terminal(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    terminal: crate::integrations::Terminal,
    enabled: bool,
) -> Result<(), String> {
    ensure_main(&window)?;
    tauri::async_runtime::spawn_blocking(move || {
        if enabled && crate::platform::application_path(terminal.bundle()).is_none() {
            return Err("未检测到该终端，请先安装终端应用".into());
        }
        let state = app.state::<Store>();
        let _guard = state.integration_lock.lock();
        integration_manager(&app)?.configure(terminal, enabled)?;
        let _ = app.emit_to("main", "control-state-changed", ());
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn cli_install_status(app: tauri::AppHandle, window: tauri::WebviewWindow) -> Result<bool, String> {
    ensure_main(&window)?;
    tauri::async_runtime::spawn_blocking(move || {
        let home = PathBuf::from(std::env::var_os("HOME").ok_or("缺少 HOME")?);
        let state = app.state::<Store>();
        let _guard = state.integration_lock.lock();
        Ok(terminal_binary(&app).is_ok_and(|helper| crate::cli_install::is_installed(&home, &helper)))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn install_cli(app: tauri::AppHandle, window: tauri::WebviewWindow) -> Result<(), String> {
    ensure_main(&window)?;
    tauri::async_runtime::spawn_blocking(move || {
        let home = PathBuf::from(std::env::var_os("HOME").ok_or("缺少 HOME")?);
        let state = app.state::<Store>();
        let _guard = state.integration_lock.lock();
        crate::cli_install::install(&home, &terminal_binary(&app)?)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn open_terminal(
    window: tauri::WebviewWindow,
    terminal: crate::integrations::Terminal,
) -> Result<(), String> {
    ensure_main(&window)?;
    tauri::async_runtime::spawn_blocking(move || {
        if crate::platform::application_path(terminal.bundle()).is_none() {
            return Err("未检测到该终端".into());
        }
        let result = std::process::Command::new("/usr/bin/open")
            .args(["-b", terminal.bundle()])
            .status()
            .map_err(|e| e.to_string())?;
        if result.success() {
            Ok(())
        } else {
            Err("无法打开终端".into())
        }
    })
    .await
    .map_err(|e| e.to_string())?
}

fn valid_remote_panel(frame: &str) -> bool {
    let mut parts = frame.split('|');
    let Some(index) = parts.next().and_then(|s| s.parse::<usize>().ok()) else { return false };
    let Some(kind) = parts.next() else { return false };
    if !matches!(kind, "git" | "command" | "option" | "path")
        && !(kind.len() == 17 && kind.starts_with('s') && kind[1..].bytes().all(|b| b.is_ascii_hexdigit())) { return false; }
    let count = parts.clone().count();
    (1..=7).contains(&count) && (1..=count).contains(&index) && parts.all(|s| {
        (1..=90).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"_./~:@+ -".contains(&b))
    })
}

fn session_caret(state: &Store, id: &str) -> Option<Rect> {
    panel_caret(state, id, false)
}

fn panel_caret(state: &Store, id: &str, remote: bool) -> Option<Rect> {
    if state.active.lock().as_deref() != Some(id) {
        return None;
    }
    let session = state.sessions.lock().get(id).cloned()?;
    let same_terminal = state
        .sessions
        .lock()
        .values()
        .filter(|s| s.context["terminal"] == session.context["terminal"])
        .count();
    if same_terminal > 1 && state.focused.lock().get(id) != Some(&true) {
        return None;
    }
    if session.running != remote || (remote && session.remote_panel.is_none()) || state.focused.lock().get(id) == Some(&false) {
        return None;
    }
    crate::platform::caret_for(session.context["terminal"].as_str()?, session.grid)
}

fn replay_current_buffer(app: &tauri::AppHandle, switched_session: bool) {
    let state = app.state::<Store>();
    if !state.enabled() {
        return;
    }
    let id = state.active.lock().clone();
    if let Some(id) = id {
        if let Some(session) = state
            .sessions
            .lock()
            .get(&id)
            .filter(|session| !session.running)
        {
            notify(
                app,
                "editBufferNotification",
                json!({"sessionId":id,"buffer":session.buffer,"cursor":session.cursor,"context":session.context,"restored":switched_session || session.restored}),
            );
        }
    }
}

#[tauri::command]
fn candidate_ready(app: tauri::AppHandle) {
    app.state::<Store>()
        .candidate_ready
        .store(true, Ordering::SeqCst);
    replay_current_buffer(&app, false);
}

#[tauri::command]
async fn manual_excerpt(window: tauri::WebviewWindow, page: String, option: Option<String>) -> Option<String> {
    if window.label() != "autocomplete" || window.state::<Store>().settings.lock()["autocomplete.documentation"] == false {
        return None;
    }
    manual::lookup(page, option).await
}

#[tauri::command]
async fn load_spec(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || specs::read(&path))
        .await
        .map_err(|error| error.to_string())?
}

fn file_path(value: &Value) -> Result<PathBuf, String> {
    let raw = value["path"].as_str().ok_or("缺少路径")?;
    let path = if let Some(rest) = raw.strip_prefix("~/") {
        PathBuf::from(std::env::var_os("HOME").ok_or("缺少 HOME")?).join(rest)
    } else {
        PathBuf::from(raw)
    };
    if path.is_absolute() {
        Ok(path)
    } else if let Some(base) = value["relativeTo"].as_str() {
        Ok(PathBuf::from(base).join(path))
    } else {
        Err("相对路径必须指定基准目录".into())
    }
}
fn selected_session(state: &Store, request: &Value) -> Result<Session, String> {
    let id = request["terminalSessionId"]
        .as_str()
        .ok_or("缺少终端会话编号")?;
    state
        .sessions
        .lock()
        .get(id)
        .cloned()
        .ok_or("终端会话已关闭".into())
}

pub fn generator_timeout(value: &Value) -> Duration {
    let secs = value["timeout"]["secs"]
        .as_str()
        .and_then(|value| value.parse::<u64>().ok())
        .or_else(|| value["timeout"]["secs"].as_u64())
        .unwrap_or(10);
    let nanos = value["timeout"]["nanos"]
        .as_u64()
        .unwrap_or(0)
        .min(999_999_999);
    Duration::from_secs(secs.min(120))
        .saturating_add(Duration::from_nanos(nanos))
        .clamp(Duration::from_millis(1), Duration::from_secs(120))
}

pub async fn run_process(value: &Value, helper: &std::path::Path, owner: &crate::process_guard::GeneratorOwner) -> Result<Value, String> {
    crate::process_guard::run(value, helper, owner, generator_timeout(value)).await
}

#[tauri::command]
async fn autocomplete_request(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    request: Value,
) -> Value {
    let id = request["id"].clone();
    if window.label() != "autocomplete" {
        return json!({"id":id,"error":"该接口仅允许本地候选面板调用"});
    }
    let result = dispatch(&app, &window, &request).await;
    match result {
        Ok(mut value) => {
            value["id"] = id;
            value
        }
        Err(error) => json!({"id":id,"error":error}),
    }
}

async fn dispatch(
    app: &tauri::AppHandle,
    panel: &tauri::WebviewWindow,
    request: &Value,
) -> Result<Value, String> {
    let state = app.state::<Store>();
    if state.shutting_down.load(Ordering::Acquire) { return Err("Beluga is shutting down".into()); }
    let (kind, value) = request
        .as_object()
        .ok_or("无效请求")?
        .iter()
        .find(|(key, _)| key.as_str() != "id")
        .ok_or("缺少请求类型")?;
    match kind.as_str() {
        "sshSpecResponse" => {
            ssh_environment::reply(value);
            Ok(json!({"success":true}))
        }
        "getSettingsPropertyRequest" | "getLocalStateRequest" => {
            let is_settings = kind == "getSettingsPropertyRequest";
            let data = if is_settings {
                state.settings.lock()
            } else {
                state.local.lock()
            };
            let selected = if let Some(key) = value["key"].as_str() {
                data.get(key).cloned().unwrap_or(Value::Null)
            } else {
                data.clone()
            };
            Ok(
                json!({if is_settings {"getSettingsPropertyResponse"} else {"getLocalStateResponse"}: {"jsonBlob":selected.to_string()}}),
            )
        }
        "updateSettingsPropertyRequest" | "updateLocalStateRequest" => {
            let key = value["key"].as_str().ok_or("缺少设置键")?;
            let is_settings = kind == "updateSettingsPropertyRequest";
            let mut data = if is_settings {
                state.settings.lock()
            } else {
                state.local.lock()
            };
            let mut next = data.clone();
            if let Some(raw) = value["value"].as_str() {
                next[key] = serde_json::from_str(raw).map_err(|e| e.to_string())?;
            } else {
                next.as_object_mut().ok_or("设置格式错误")?.remove(key);
            }
            write_json(
                state.dir.join(if is_settings {
                    "settings.json"
                } else {
                    "state.json"
                }),
                &next,
            )?;
            *data = next;
            notify(
                app,
                if is_settings {
                    "settingsChangedNotification"
                } else {
                    "localStateChangedNotification"
                },
                json!({"jsonBlob":data.to_string()}),
            );
            Ok(json!({"success":true}))
        }
        "runProcessRequest" => {
            if !state.enabled() {
                return Err("自动补全已暂停".into());
            }
            let mut execution = value.clone();
            if value["terminalSessionId"]
                .as_str()
                .is_some_and(|id| !id.is_empty())
            {
                let session = selected_session(&state, value)?;
                let mut env = session.context["environmentVariables"]
                    .as_array()
                    .cloned()
                    .unwrap_or_default();
                env.extend(value["env"].as_array().into_iter().flatten().cloned());
                execution["env"] = json!(env);
                if execution["workingDirectory"].as_str().is_none() {
                    execution["workingDirectory"] =
                        session.context["currentWorkingDirectory"].clone();
                }
            }
            Ok(json!({"runProcessResponse":run_process(&execution, &terminal_binary(app)?, &state.generators).await?}))
        }
        "readFileRequest" => Ok(
            json!({"readFileResponse":{"text":std::fs::read_to_string(file_path(&value["path"])?).map_err(|e|e.to_string())?}}),
        ),
        "contentsOfDirectoryRequest" => {
            let mut names = Vec::new();
            for entry in
                std::fs::read_dir(file_path(&value["directory"])?).map_err(|e| e.to_string())?
            {
                let entry = entry.map_err(|e| e.to_string())?;
                let mut name = entry.file_name().to_string_lossy().into_owned();
                if entry.path().is_dir() {
                    name.push('/');
                }
                names.push(name);
            }
            Ok(json!({"contentsOfDirectoryResponse":{"fileNames":names}}))
        }
        "destinationOfSymbolicLinkRequest" => Ok(
            json!({"destinationOfSymbolicLinkResponse":{"destination":{"path":std::fs::canonicalize(file_path(&value["path"])?).map_err(|e|e.to_string())?.to_string_lossy()}}}),
        ),
        "insertTextRequest" => {
            if !state.enabled() {
                return Err("自动补全已暂停，已拒绝过期的补全插入".into());
            }
            let session = selected_session(&state, value)?;
            if session_caret(
                &state,
                value["terminalSessionId"]
                    .as_str()
                    .ok_or("缺少终端会话编号")?,
            )
            .is_none()
            {
                return Err("终端未聚焦，拒绝过期的补全写回".into());
            }
            if session.running {
                return Err("命令执行期间拒绝补全插入".into());
            }
            state.usage.send(
                value["terminalSessionId"].as_str().ok_or("Missing session")?,
                &session,
                json!({"kind":"insert","text":value["text"].as_str().or(value["update"]["insertion"].as_str()).unwrap_or(""),"expectedBuffer":value["update"]["insertionBuffer"]}),
                value["update"]["completionSource"].as_str(),
            )?;
            Ok(json!({"success":true}))
        }
        "updateApplicationPropertiesRequest" => {
            let id = value["currentTerminalSessionId"].as_str();
            if let Some(id) = id {
                let session = state
                    .sessions
                    .lock()
                    .get(id)
                    .cloned()
                    .ok_or("终端会话已关闭")?;
                // A local heartbeat can arrive after SSH took ownership of this pane.
                if session.running || state.active.lock().as_deref() != Some(id) {
                    return Ok(json!({"success":true}));
                }
                let mut configured = value.clone();
                let settings = state.settings.lock();
                configured["keybindingOverrides"] = Value::Object(
                    settings
                        .as_object()
                        .into_iter()
                        .flatten()
                        .filter(|(key, _)| key.starts_with("autocomplete.keybindings."))
                        .map(|(key, value)| (key.clone(), value.clone()))
                        .collect(),
                );
                configured["onlyShowOnTab"] = settings["autocomplete.onlyShowOnTab"].clone();
                configured["acceptKey"] = json!(completion_accept_key(&settings));
                drop(settings);
                *state.intercept_request.lock() = configured.clone();
                *state.intercept_updated.lock() = Some(Instant::now());
                let effective = leased_intercepts(
                    &configured,
                    state.enabled() && session_caret(&state, id).is_some(),
                    state.panel_visible.load(Ordering::SeqCst),
                );
                send(&session, json!({"kind":"intercept","value":effective}))?;
                if value["interceptBoundKeystrokes"].as_bool() == Some(false) {
                    panel.hide().map_err(|e| e.to_string())?;
                    state.panel_visible.store(false, Ordering::SeqCst);
                }
            }
            Ok(json!({"success":true}))
        }
        "positionWindowRequest" => {
            if !state.enabled() {
                let _ = panel.hide();
                state.panel_visible.store(false, Ordering::SeqCst);
                return Ok(json!({"positionWindowResponse":{"isAbove":false,"isClipped":false}}));
            }
            let remote = value["remoteSession"].as_str();
            if remote.is_none() && value["dryrun"].as_bool() != Some(true) {
                *state.panel_request.lock() = value.clone();
            }
            let active_id = state.active.lock().clone();
            let Some(caret) = active_id
                .as_deref()
                .filter(|id| remote.is_none_or(|expected| expected == *id))
                .and_then(|id| panel_caret(&state, id, remote.is_some()))
            else {
                let _ = panel.hide();
                return Err("无法取得终端光标位置；请核对辅助功能权限".into());
            };
            let monitor = panel
                .available_monitors()
                .map_err(|e| e.to_string())?
                .into_iter()
                .find(|m| {
                    let p = m.position().to_logical::<f64>(m.scale_factor());
                    let s = m.size().to_logical::<f64>(m.scale_factor());
                    caret.x >= p.x
                        && caret.x < p.x + s.width
                        && caret.y >= p.y
                        && caret.y < p.y + s.height
                })
                .ok_or("找不到光标所在显示器")?;
            let p = monitor.position().to_logical::<f64>(monitor.scale_factor());
            let s = monitor.size().to_logical::<f64>(monitor.scale_factor());
            let (rect, above, clipped) = place_panel(
                caret,
                Rect {
                    x: p.x,
                    y: p.y,
                    width: s.width,
                    height: s.height,
                },
                value["size"]["width"].as_f64().unwrap_or(320.),
                value["size"]["height"].as_f64().unwrap_or(140.),
                value["anchor"]["x"].as_f64().unwrap_or(0.),
                value["anchor"]["y"].as_f64().unwrap_or(0.),
            );
            if value["dryrun"].as_bool() != Some(true) {
                panel
                    .set_size(tauri::LogicalSize::new(rect.width, rect.height))
                    .map_err(|e| e.to_string())?;
                panel
                    .set_position(tauri::LogicalPosition::new(rect.x, rect.y))
                    .map_err(|e| e.to_string())?;
                if rect.width > 1. && rect.height > 1. {
                    panel.show().map_err(|e| e.to_string())?;
                    state.panel_visible.store(true, Ordering::SeqCst);
                }
            }
            Ok(json!({"positionWindowResponse":{"isAbove":above,"isClipped":clipped}}))
        }
        "historyQueryRequest" => {
            if !state.history.lock().readable() {
                return Ok(json!({"historyQueryResponse":{"jsonArray":"[]"}}));
            }
            let db = rusqlite::Connection::open(state.dir.join("history.sqlite"))
                .map_err(|e| e.to_string())?;
            let mut statement = db
                .prepare(value["query"].as_str().ok_or("缺少查询")?)
                .map_err(|e| e.to_string())?;
            if !statement.readonly() {
                return Err("历史接口只允许读取".into());
            }
            let columns = statement
                .column_names()
                .iter()
                .map(|v| v.to_string())
                .collect::<Vec<_>>();
            let rows = statement
                .query_map([], |row| {
                    let mut result = serde_json::Map::new();
                    for (index, key) in columns.iter().enumerate() {
                        use rusqlite::types::ValueRef;
                        let value = match row.get_ref(index)? {
                            ValueRef::Null => Value::Null,
                            ValueRef::Integer(v) => json!(v),
                            ValueRef::Real(v) => json!(v),
                            ValueRef::Text(v) => json!(String::from_utf8_lossy(v)),
                            ValueRef::Blob(_) => Value::Null,
                        };
                        result.insert(key.clone(), value);
                    }
                    Ok(Value::Object(result))
                })
                .map_err(|e| e.to_string())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;
            Ok(
                json!({"historyQueryResponse":{"jsonArray":serde_json::to_string(&rows).map_err(|e|e.to_string())?}}),
            )
        }
        "telemetryTrackRequest"
        | "telemetryPageRequest"
        | "aggregateSessionMetricActionRequest" => Ok(json!({"success":true})),
        "pingRequest" => Ok(json!({"pingResponse":{}})),
        _ => Err(format!("未支持的补全宿主请求：{kind}")),
    }
}

pub fn run() {
    let dir = data_dir();
    std::fs::create_dir_all(&dir).expect("无法创建应用目录");
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
        .expect("无法设置应用目录权限");
    let socket = dir.join("broker.sock");
    if socket.exists() {
        if UnixStream::connect(&socket).is_ok() {
            eprintln!("Beluga 已在运行");
            return;
        }
        std::fs::remove_file(&socket).expect("无法移除失效 socket");
    }
    let listener = UnixListener::bind(&socket).expect("无法启动终端会话服务");
    std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o600))
        .expect("无法设置 socket 权限");
    let db = rusqlite::Connection::open(dir.join("history.sqlite")).expect("无法打开历史数据库");
    db.execute_batch("CREATE TABLE IF NOT EXISTS history(command TEXT NOT NULL,shell TEXT,session_id TEXT,cwd TEXT,start_time INTEGER,exit_code INTEGER);").expect("无法建立历史表");
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .register_asynchronous_uri_scheme_protocol("beluga", |_ctx, request, responder| {
            tauri::async_runtime::spawn_blocking(move || {
            let url=tauri::Url::parse(&request.uri().to_string()).ok();
            let mut mime="image/png";
            let data=if url.as_ref().is_some_and(|url|url.host_str()==Some("template")) {
                mime="image/svg+xml";
                let color=url.as_ref().and_then(|url|url.query_pairs().find(|(key,_)|key=="color").map(|(_,value)|value.into_owned())).filter(|value|value.len()==6 && value.chars().all(|c|c.is_ascii_hexdigit())).unwrap_or_else(||"628dad".into());
                format!("<svg xmlns='http://www.w3.org/2000/svg' width='64' height='64'><rect width='64' height='64' rx='12' fill='#{color}'/></svg>").into_bytes()
            } else {
                url.and_then(|url| {
                    let path=percent_encoding::percent_decode_str(url.path()).decode_utf8().ok()?;
                    crate::platform::file_icon(&path)
                }).unwrap_or_else(||include_bytes!("../../packages/autocomplete/src/assets/command.png").to_vec())
            };
            responder.respond(tauri::http::Response::builder().header("Content-Type",mime).header("Cache-Control","private, max-age=300").header("Access-Control-Allow-Origin","*").body(data).expect("合法图标响应"));
            });
        })
        .on_window_event(|window,event| {
            if window.label()=="main" || window.label()==crate::updater::LABEL {
                if let tauri::WindowEvent::CloseRequested {api,..}=event { api.prevent_close(); let _=window.hide(); }
            }
        })
        .manage(Store { extensions:Default::default(), usage:usage::Usage::open(&dir), snippets:Default::default(), history:Mutex::new(smart::History::open(&dir, &db)), settings:Mutex::new(read_json(dir.join("settings.json"))), local:Mutex::new(read_json(dir.join("state.json"))), dir, sessions:Mutex::new(HashMap::new()), active:Mutex::new(None), candidate_ready:AtomicBool::new(false), panel_request:Mutex::new(json!({})), intercept_request:Mutex::new(json!({})), intercept_updated:Mutex::new(None), shutting_down:AtomicBool::new(false), generators:crate::process_guard::GeneratorOwner::default(), panel_visible:AtomicBool::new(false), contexts:Mutex::new(HashMap::new()), integration_lock:Mutex::new(()), focused:Mutex::new(HashMap::new()) })
        .invoke_handler(tauri::generate_handler![sync::device_sync, extensions::extensions, usage::usage_stats, snippets::apply_snippet, snippets::snippets, smart::history_settings, smart::smart_candidates, smart::accept_history, app_status, terminal_status, candidate_ready, autocomplete_request, load_spec, manual_excerpt, examples::command_examples, examples::copy_example, cli_help::cli_help, get_completion_scheme, set_completion_scheme, set_completion_accept_key, set_documentation_preview, set_shell_mode, set_ssh_panel, get_app_language, sync_app_menu, set_app_language, set_completion_enabled, open_accessibility_settings, open_project_repository, reveal_current_application, configure_terminal, cli_install_status, install_cli, open_terminal, crate::status_menu::status_menu_action, crate::updater::open_update_panel, crate::updater::update_status, crate::updater::set_auto_update, crate::updater::check_app_update, crate::updater::download_app_update, crate::updater::cancel_app_update, crate::updater::install_app_update, crate::updater::close_update_panel, crate::permission_guide::permission_guide_info, crate::permission_guide::drag_current_application, crate::permission_guide::close_permission_guide])
        .setup(move |app| {
            crate::status_menu::install(app.handle())?;
            crate::updater::setup(app.handle())?;
            sync::start(app.handle().clone());
            let handle = app.handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                let state = handle.state::<Store>();
                let _guard = state.integration_lock.lock();
                if let Err(error) = integration_manager(&handle).and_then(|manager| manager.refresh_application_path()) {
                    eprintln!("Beluga 终端启动脚本未更新：{error}");
                }
            });
            let handle=app.handle().clone();
            std::thread::spawn(move ||broker(handle,listener));
            let handle=app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut last_remote = None;
                loop {
                    tokio::time::sleep(Duration::from_millis(80)).await;
                    let state=handle.state::<Store>();
                    if state.shutting_down.load(Ordering::Acquire) { break; }
                    let intercept=state.intercept_request.lock().clone();
                    let fresh=frontend_lease_fresh(*state.intercept_updated.lock(), Instant::now());
                    let wants=intercept["interceptBoundKeystrokes"].as_bool()==Some(true);
                    let frame=state.panel_request.lock().clone();
                    let id=intercept["currentTerminalSessionId"].as_str();
                    let session=id.and_then(|id|state.sessions.lock().get(id).cloned()).filter(|s|!s.running);
                    let has_focus=fresh && crate::platform::trusted() && id.is_some_and(|id| session_caret(&state, id).is_some());
                    let allowed=state.enabled() && fresh && session.is_some() && has_focus;
                    let available=allowed && wants;
                    let Some(panel)=handle.get_webview_window("autocomplete") else {break};
                    let active = state.active.lock().clone();
                    let remote = active.and_then(|id| {
                        let frame = state.sessions.lock().get(&id)?.remote_panel.clone()?;
                        (state.enabled() && crate::platform::trusted()).then_some((id, frame))
                    });
                    if remote != last_remote {
                        let _ = handle.emit_to("autocomplete", "ssh-panel", remote.as_ref().map(|(_, frame)| frame));
                        last_remote = remote.clone();
                    }
                    if let Some((id, frame)) = remote {
                        let rows = frame.split('|').count() - 2;
                        let request = json!({"positionWindowRequest":{"remoteSession":id,"size":{"width":360,"height":rows * 28 + 58}}});
                        if dispatch(&handle, &panel, &request).await.is_err() {
                            let _ = panel.hide();
                            state.panel_visible.store(false, Ordering::SeqCst);
                        }
                        continue;
                    }
                    if available && frame.get("size").is_some() {
                        if dispatch(&handle,&panel,&json!({"positionWindowRequest":frame})).await.is_err() {
                            let _=panel.hide(); state.panel_visible.store(false,Ordering::SeqCst);
                        }
                    } else {
                        if state.panel_visible.swap(false,Ordering::SeqCst) { let _=panel.hide(); }
                    }
                    if let Some(session)=session {
                        let effective=leased_intercepts(&intercept, allowed, available && state.panel_visible.load(Ordering::SeqCst));
                        let _=send(&session,json!({"kind":"intercept","value":effective}));
                    }
                }
            });
            Ok(())
        })
        .build(tauri::generate_context!()).expect("Beluga 启动失败")
        .run(move |app, event| match event {
            tauri::RunEvent::Reopen { .. } => crate::status_menu::show_main(app),
            tauri::RunEvent::ExitRequested { .. } => release_input(&app.state::<Store>()),
            tauri::RunEvent::Exit => {
                release_input(&app.state::<Store>());
                app.state::<Store>().usage.flush();
                crate::updater::on_quit(app);
                crate::status_menu::shutdown();
                let _ = std::fs::remove_file(&socket);
            }
            _ => {}
        });
}
