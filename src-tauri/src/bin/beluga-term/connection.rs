use super::configured_bindings;
use beluga::input::Binding;
use beluga::input_safety::{
    connect_bounded, read_message, InterceptLease, Notifications, PtyQueue, IO_BUDGET,
};
use beluga::terminal_model::TerminalModel;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::{
    io::BufReader,
    os::unix::net::UnixStream,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

// Only the reader replaces the transport. Never hold this lock across socket I/O.
pub(super) struct Connection {
    state: Mutex<State>,
}

struct State {
    socket: Notifications,
    lease: InterceptLease,
    generation: u64,
    focus: Option<bool>,
    focus_epoch: u64,
    echo: super::echo::Echo,
    prefixes: std::collections::HashMap<u64, beluga::input::PrefixDelivery>,
    prefix_id: u64,
    input_revision: u64,
    awaiting_edit: bool,
    expected_cursor: Option<u64>,
    pending: Option<PendingInsertion>,
    latest: Option<Value>,
}

struct PendingInsertion {
    token: String,
    expected: String,
    before: String,
    chars: usize,
    expires: Instant,
}

impl PendingInsertion {
    fn new(value: &Value, before: &str, cursor: usize) -> Option<Self> {
        let token = value["usageToken"].as_str()?.to_owned();
        let expected = if value["kind"] == "snippet" {
            value["payload"].as_str()?.lines().next()?.to_owned()
        } else {
            let offset = before.char_indices().chain(std::iter::once((before.len(), '\0')))
                .scan(0, |units, (i, c)| { let pos = *units; *units += c.len_utf16(); Some((pos, i)) })
                .find(|(pos, _)| *pos == cursor)?.1;
            let mut prefix = before[..offset].to_owned();
            let input = value["text"].as_str()?.trim_end_matches("\x1b[D");
            for c in input.chars() {
                if c == '\x08' { prefix.pop()?; }
                else if c.is_control() { return None; }
                else { prefix.push(c); }
            }
            prefix.push_str(&before[offset..]);
            prefix
        };
        let chars = expected.chars().count().saturating_sub(before.chars().count());
        (expected != before).then(|| Self {
            token,
            expected,
            before: before.to_owned(),
            chars,
            expires: Instant::now() + Duration::from_secs(2),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_focus_takes_precedence_over_a_late_rex_reply() {
        let (out, _peer) = UnixStream::pair().unwrap();
        let connection = Connection::new(Notifications::new(out));
        connection.focus("a", false);
        connection.initial_focus("a", true);
        assert_eq!(connection.state.lock().focus, Some(false));
        connection.focus("a", true);
        connection.initial_focus("a", false);
        assert_eq!(connection.state.lock().focus, Some(true));
    }
}

impl State {
    fn set_focus(&mut self, id: &str, focused: bool) {
        self.focus_epoch = self.focus_epoch.wrapping_add(1);
        self.echo = Default::default();
        self.focus = Some(focused);
        if !focused {
            self.pending = None;
            self.lease.revoke();
        }
        self.socket
            .send(json!({"kind":"focus", "sessionId":id, "focused":focused}));
    }
}

impl Connection {
    pub fn new(socket: Notifications) -> Self {
        Self {
            state: Mutex::new(State {
                socket,
                lease: InterceptLease::default(),
                generation: 0,
                focus: None,
                focus_epoch: 0,
                echo: Default::default(),
                prefixes: Default::default(),
                prefix_id: 0,
                input_revision: 0,
                awaiting_edit: false,
                expected_cursor: None,
                pending: None,
                latest: None,
            }),
        }
    }

    pub fn revoke(&self) {
        if let Some(mut state) = self.state.try_lock() {
            state.lease.revoke();
        }
    }

    pub fn close(&self) {
        let mut state = self.state.lock();
        state.lease.revoke();
        state.socket.close();
    }

    pub fn initial_focus(&self, id: &str, focused: bool) {
        let mut state = self.state.lock();
        // A real focus event received during the query always wins.
        if state.focus.is_none() {
            state.set_focus(id, focused);
        }
    }

    pub fn focus(&self, id: &str, focused: bool) {
        self.state.lock().set_focus(id, focused);
    }

    // Confirm once from terminal output, including edits hidden during snippet tab stops.
    pub fn confirm_insertion(&self, id: &str, buffer: &str) {
        let mut state = self.state.lock();
        let Some(pending) = state.pending.take() else { return; };
        if Instant::now() > pending.expires { return; }
        if pending.expected == buffer {
            state.socket.send(json!({"kind":"inserted", "sessionId":id, "token":pending.token, "chars":pending.chars}));
        } else if pending.expected.starts_with(buffer) || pending.before.starts_with(buffer) {
            // ZLE can echo the removal of a trigger before writing its replacement.
            state.pending = Some(pending);
        }
    }

    // Serialize state changes with replay. Never retain key events or history.
    pub fn note_input(&self, bytes: &[u8]) {
        // Echo hints are optional. Never stall delivery to the PTY for one.
        let Some(mut state) = self.state.try_lock() else { return; };
        if state.latest.as_ref().is_some_and(|event| event["kind"] == "buffer") {
            state.echo.record(bytes);
        }
    }

    // Serialize PTY queue writes with the final completion check. An edit can
    // already be in the queue while the terminal model still shows the old line.
    pub fn forward_input(&self, writer: &PtyQueue, bytes: &[u8]) -> bool {
        let Some(mut state) = self.state.try_lock_for(Duration::from_millis(5)) else { return false; };
        Self::queue_input(&mut state, writer, bytes)
    }

    fn queue_input(state: &mut State, writer: &PtyQueue, bytes: &[u8]) -> bool {
        if !writer.enqueue(bytes) { return false; }
        state.input_revision = state.input_revision.wrapping_add(1);
        if !matches!(bytes, b"\x1b[I" | b"\x1b[O") {
            let unresolved = state.awaiting_edit && state.expected_cursor.is_none();
            state.awaiting_edit = state.latest.as_ref().is_some_and(|e| e["kind"] == "buffer");
            // The UI hint expires independently. A partial redraw is not an
            // acknowledgement of all printable input queued for this line.
            // Track UTF-16 cursor units, never retain raw input for this guard.
            let cursor = state.expected_cursor.or_else(|| state.latest.as_ref()?.get("cursor")?.as_u64());
            state.expected_cursor = if state.awaiting_edit && !unresolved {
                std::str::from_utf8(bytes).ok()
                    .filter(|s| !s.chars().any(char::is_control))
                    .and_then(|s| cursor?.checked_add(s.encode_utf16().count() as u64))
            } else { None };
        }
        true
    }

    pub fn input_revision(&self) -> u64 {
        self.state.lock().input_revision
    }

    pub fn publish_buffer(&self, event: Value, revision: u64) {
        self.publish_at(event, Some(revision));
    }

    pub fn publish(&self, event: Value) {
        self.publish_at(event, None);
    }

    fn publish_at(&self, mut event: Value, revision: Option<u64>) {
        let mut state = self.state.lock();
        if event["kind"] == "buffer" {
            let State { latest, echo, focus_epoch, .. } = &mut *state;
            if let (Some(before), Some(after)) = (latest.as_ref().and_then(|e| e["buffer"].as_str()), event["buffer"].as_str()) {
                if echo.consume(before, after) {
                    event["typedEcho"] = json!(true);
                    event["focusEpoch"] = json!(*focus_epoch);
                }
            }
            if revision == Some(state.input_revision)
                && state.expected_cursor.is_some_and(|target| event["cursor"].as_u64() == Some(target))
                && state.latest.as_ref().is_none_or(|old| old["buffer"] != event["buffer"] || old["cursor"] != event["cursor"])
            {
                state.awaiting_edit = false;
                state.expected_cursor = None;
            }
        }
        if event["kind"] == "running" {
            state.awaiting_edit = false;
            state.expected_cursor = None;
            state.echo = Default::default();
            state.focus_epoch = state.focus_epoch.wrapping_add(1);
            state.pending = None;
            state.lease.revoke();
        }
        if event["kind"] == "running" || event["kind"] == "buffer" {
            state.latest = Some(event.clone());
        }
        state.socket.send(event);
    }

    pub fn bindings(&self) -> (u64, Vec<Binding>) {
        let Some(mut state) = self.state.try_lock_for(Duration::from_millis(5)) else {
            return (0, Vec::new());
        };
        state.echo.expire();
        let bindings = if state.socket.alive() && state.focus != Some(false) {
            state
                .lease
                .current(Instant::now())
                .map(configured_bindings)
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        (state.generation, bindings)
    }

    pub fn key(&self, generation: u64, prefix: Option<beluga::input::PrefixDelivery>, mut event: Value) -> bool {
        let Some(mut state) = self.state.try_lock_for(Duration::from_millis(5)) else { return false; };
        if state.generation != generation || state.focus == Some(false) || state.lease.current(Instant::now()).is_none() {
            return false;
        }
        if let Some(delivery) = prefix {
            if state.prefixes.len() >= 16 { return false; }
            state.prefix_id = state.prefix_id.wrapping_add(1);
            let id = state.prefix_id;
            event["prefixId"] = json!(id);
            if !state.socket.send(event) { return false; }
            state.prefixes.insert(id, delivery);
            true
        } else {
            state.socket.send(event)
        }
    }

    fn restore(&self, socket: Notifications, id: &str) {
        let mut state = self.state.lock();
        state.pending = None;
        state.generation += 1;
        state.prefixes.clear();
        state.focus_epoch = state.focus_epoch.wrapping_add(1);
        state.echo = Default::default();
        state.lease.revoke();
        state.socket = socket;
        if let Some(focused) = state.focus {
            state
                .socket
                .send(json!({"kind":"focus", "sessionId":id, "focused":focused}));
        }
        if let Some(mut event) = state.latest.clone() {
            // A background shell may reconnect before the focused pane. Do not
            // let its cached prompt win the broker's single-session fallback.
            if event["kind"] == "buffer" {
                event["restored"] = Value::Bool(true);
                event["typedEcho"] = Value::Bool(false);
            }
            state.socket.send(event);
        }
    }

    pub fn run(
        self: &std::sync::Arc<Self>,
        mut stream: UnixStream,
        path: &Path,
        id: &str,
        model: &Mutex<TerminalModel>,
        writer: &PtyQueue,
        stopped: &AtomicBool,
    ) {
        let search_marker = path.parent().map(|base| base.join("sessions").join(id).join("history-active"));
        loop {
            let mut reader = BufReader::new(stream);
            while let Ok(Some(value)) = read_message(&mut reader) {
                if stopped.load(Ordering::Acquire) || !self.state.lock().socket.alive() {
                    break;
                }
                let prefix = value["prefixId"].as_u64().and_then(|id| self.state.lock().prefixes.remove(&id));
                // Late completion responses cannot act as keys in the history picker.
                if search_marker.as_ref().is_some_and(|marker| marker.exists())
                    && matches!(value["kind"].as_str(), Some("passthrough" | "insert" | "snippet"))
                {
                    continue;
                }
                match value["kind"].as_str() {
                    Some("probeRexFocus") => {
                        let Some(probe_id) = value["probeId"].as_u64() else { continue; };
                        let Some(epoch) = value["epoch"].as_u64() else { continue; };
                        if self.state.lock().focus_epoch != epoch || search_marker.as_ref().is_some_and(|p| p.exists()) { continue; }
                        let connection = self.clone();
                        let id = id.to_owned();
                        let _ = std::thread::Builder::new().spawn(move || {
                            if super::rex::selected_pane() != Some(true) { return; }
                            let state = connection.state.lock();
                            if state.focus_epoch == epoch {
                                state.socket.send(json!({"kind":"rexFocused","sessionId":id,"epoch":epoch,"probeId":probe_id}));
                            }
                        });
                    }
                    Some("rexFocusAccepted") => {
                        let mut state = self.state.lock();
                        if value["epoch"].as_u64() == Some(state.focus_epoch) {
                            state.focus = Some(true);
                            state.focus_epoch = state.focus_epoch.wrapping_add(1);
                        }
                    }
                    Some("passthrough") => {
                        let bytes = value["bytes"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(|v| v.as_u64().and_then(|n| u8::try_from(n).ok()))
                            .collect::<Vec<_>>();
                        // Rejected shortcuts are raw input too. Keep the delivery
                        // claim and the pending-edit barrier on the same queue path.
                        let forward = || Self::queue_input(&mut self.state.lock(), writer, &bytes);
                        let sent = if let Some(delivery) = prefix {
                            delivery.deliver(forward)
                        } else if value["prefixId"].is_u64() {
                            continue;
                        } else {
                            forward()
                        };
                        if !sent {
                            break;
                        }
                    }
                    Some("insert" | "snippet") => {
                        let (revision, check_in_shell) = {
                            let state = self.state.lock();
                            if !state.socket.alive() || state.focus == Some(false) { continue; }
                            (state.input_revision, state.awaiting_edit && state.expected_cursor.is_none())
                        };
                        let Some(snapshot) = model.lock().snapshot() else {
                            continue;
                        };
                        if value["expectedBuffer"]
                            .as_str()
                            .is_some_and(|expected| expected != snapshot.buffer)
                        {
                            continue;
                        }
                        // For opaque input (e.g. a batch containing DEL), only ZLE
                        // can compare the line after processing every earlier key.
                        let position = snapshot.buffer.encode_utf16().take(snapshot.cursor)
                            .filter(|unit| !(0xdc00..=0xdfff).contains(unit)).count();
                        let guarded;
                        let payload = if value["kind"] == "snippet" {
                            if snapshot.cursor != snapshot.buffer.encode_utf16().count() { continue; }
                            let Some(payload) = value["payload"].as_str() else { continue; };
                            Some(payload)
                        } else if check_in_shell {
                            let Some(text) = value["text"].as_str() else { continue; };
                            let Some(result) = super::echo::guarded_edit(&snapshot.buffer, position, text) else { continue; };
                            guarded = result;
                            Some(guarded.as_str())
                        } else { None };
                        let staged = if let Some(payload) = payload {
                            let Some(dir) = path.parent().map(|base|base.join("sessions").join(id)) else {continue};
                            if snapshot.buffer.contains(['\n','\r']) {continue}
                            let target = dir.join("snippet-input");
                            // The widget truncates its one-shot payload after consumption.
                            if target.metadata().is_ok_and(|m| m.len() != 0) {continue}
                            let tmp = dir.join("snippet.tmp");
                            if std::fs::write(&tmp,format!("{position}\n{}\n{payload}",snapshot.buffer))
                                .and_then(|_| std::fs::rename(&tmp, &target)).is_err() {
                                let _ = std::fs::remove_file(tmp);
                                continue;
                            }
                            Some(target)
                        } else { None };
                        // Never hold either lock across snippet file I/O. Keep both
                        // through the nonblocking enqueue so input cannot overtake it.
                        let model_guard = model.lock();
                        let mut state = self.state.lock();
                        if state.input_revision != revision || (state.awaiting_edit && !check_in_shell)
                            || !state.socket.alive() || state.focus == Some(false)
                            || !state.latest.as_ref().is_some_and(|e| e["kind"] == "buffer" && e["buffer"] == snapshot.buffer && e["cursor"] == snapshot.cursor)
                            || model_guard.snapshot().as_ref() != Some(&snapshot)
                        {
                            drop(state);
                            drop(model_guard);
                            if let Some(file) = staged { let _ = std::fs::remove_file(file); }
                            continue;
                        }
                        state.pending = None;
                        if let Some(file) = staged {
                            // Only the private widget key goes through the PTY, never the template.
                            if !writer.enqueue(b"\x1b[697;42~") {
                                drop(state);
                                drop(model_guard);
                                let _ = std::fs::remove_file(file);
                                break;
                            }
                        } else if let Some(text) = value["text"].as_str() {
                            if !writer.enqueue(text.as_bytes()) {
                                break;
                            }
                        }
                        state.pending = PendingInsertion::new(&value, &snapshot.buffer, snapshot.cursor);
                    }
                    Some("intercept") => {
                        let mut state = self.state.lock();
                        // A late frontend heartbeat must not rearm Tab during SSH,
                        // password entry or any other foreground command.
                        if state.focus != Some(false)
                            && state.latest.as_ref().is_some_and(|event| event["kind"] == "buffer")
                        {
                            state.lease.renew(value["value"].clone(), Instant::now());
                        }
                    }
                    _ => {}
                }
            }
            self.close();
            drop(reader);
            let mut delay = Duration::from_millis(250);
            loop {
                std::thread::sleep(delay);
                if stopped.load(Ordering::Acquire) {
                    return;
                }
                delay = (delay * 2).min(Duration::from_secs(3));
                let Ok(next) = connect_bounded(path, IO_BUDGET) else {
                    continue;
                };
                let Ok(output) = next.try_clone() else {
                    continue;
                };
                if stopped.load(Ordering::Acquire) {
                    return;
                }
                self.restore(Notifications::new(output), id);
                stream = next;
                break;
            }
        }
    }
}
