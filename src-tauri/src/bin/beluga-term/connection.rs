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

    pub fn publish(&self, mut event: Value) {
        let mut state = self.state.lock();
        if event["kind"] == "buffer" {
            let State { latest, echo, focus_epoch, .. } = &mut *state;
            if let (Some(before), Some(after)) = (latest.as_ref().and_then(|e| e["buffer"].as_str()), event["buffer"].as_str()) {
                if echo.consume(before, after) {
                    event["typedEcho"] = json!(true);
                    event["focusEpoch"] = json!(*focus_epoch);
                }
            }
        }
        if event["kind"] == "running" {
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
                        let forward = || writer.enqueue(&bytes);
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
                        let Some(snapshot) = model.lock().snapshot() else {
                            continue;
                        };
                        if value["expectedBuffer"]
                            .as_str()
                            .is_some_and(|expected| expected != snapshot.buffer)
                        {
                            continue;
                        }
                        let mut state = self.state.lock();
                        state.pending = None;
                        if !state.socket.alive() || state.focus == Some(false) {
                            continue;
                        }
                        if value["kind"] == "snippet" {
                            let Some(payload) = value["payload"].as_str() else {continue};
                            let Some(dir) = path.parent().map(|base|base.join("sessions").join(id)) else {continue};
                            if snapshot.cursor != snapshot.buffer.encode_utf16().count() || snapshot.buffer.contains(['\n','\r']) {continue}
                            let tmp = dir.join("snippet.tmp");
                            if std::fs::write(&tmp,format!("{}\n{payload}",snapshot.buffer)).and_then(|_|std::fs::rename(tmp,dir.join("snippet-input"))).is_err(){continue}
                            // Only the private widget key goes through the PTY, never the template.
                            if !writer.enqueue(b"\x1b[697;42~") {break}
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
