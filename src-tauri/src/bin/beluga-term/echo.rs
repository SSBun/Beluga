use std::time::{Duration, Instant};

// Only correlate short, forwarded input at a live prompt. A paste, shortcut,
// cursor edit, command transition or stale echo falls back to normal parsing.
#[derive(Default)]
pub(super) struct Echo {
    bytes: [u8; 16],
    len: usize,
    started: Option<Instant>,
}

// Encode a normal edit for the existing ZLE compare-and-set
// widget. Only the frontend's erase, literal text and cursor-left grammar
// is supported. Never pass arbitrary control bytes to the shell.
pub(super) fn guarded_edit(before: &str, position: usize, text: &str) -> Option<String> {
    let literal = text.trim_start_matches('\u{8}');
    let erase = text.len() - literal.len();
    let body = literal.trim_end_matches("\x1b[D");
    if body.chars().any(char::is_control) {
        return None;
    }
    let keep = position.checked_sub(erase)?;
    let line: String = before
        .chars()
        .take(keep)
        .chain(body.chars())
        .chain(before.chars().skip(position))
        .collect();
    let cursor = (keep + body.chars().count()).checked_sub((literal.len() - body.len()) / 3)?;
    Some(format!("{line}\n{cursor} 0\n"))
}

impl Echo {
    pub fn expire(&mut self) {
        if self
            .started
            .is_some_and(|t| t.elapsed() > Duration::from_millis(250))
        {
            *self = Self::default();
        }
    }

    pub fn record(&mut self, bytes: &[u8]) {
        self.expire();
        if bytes.is_empty()
            || bytes.len() > 8
            || self.len + bytes.len() > self.bytes.len()
            || !bytes.iter().all(|b| matches!(b, b' '..=b'~'))
        {
            *self = Self::default();
            return;
        }
        self.started.get_or_insert_with(Instant::now);
        self.bytes[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
    }

    pub fn consume(&mut self, before: &str, after: &str) -> bool {
        self.expire();
        if self.len == 0 || before == after {
            return false;
        }
        let Some(delta) = after
            .strip_prefix(before)
            .filter(|s| self.bytes[..self.len].starts_with(s.as_bytes()))
        else {
            *self = Self::default();
            return false;
        };
        self.bytes.copy_within(delta.len()..self.len, 0);
        self.len -= delta.len();
        self.bytes[self.len..].fill(0);
        if self.len == 0 {
            self.started = None;
        }
        true
    }
}
