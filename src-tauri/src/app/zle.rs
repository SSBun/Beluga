//! ZLE sends JSON, but needs no JSON parser or per-keystroke subprocess.
//! Replies are revision-scoped records. Only the final edit field is free text.
use super::Session;
use crate::completion_input::{configured_bindings, guarded_edit};
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn normalize(value: &mut Value) {
    if value["kind"] == "buffer" && value["context"]["zleRevision"].is_u64() {
        let pos = value["cursor"].as_u64().unwrap_or_default() as usize;
        let units: usize = value["buffer"]
            .as_str()
            .unwrap_or_default()
            .chars()
            .take(pos)
            .map(char::len_utf16)
            .sum();
        value["cursor"] = units.into();
    }
}

pub(super) fn send(session: &Session, revision: u64, msg: &Value) -> Result<(), String> {
    let record = match msg["kind"].as_str() {
        Some("intercept") => {
            let config = &msg["value"];
            let ms = config["leaseMs"].as_u64().unwrap_or(0).min(400);
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis();
            let mut record = format!("keys|{revision}|{}|", now + u128::from(ms));
            if ms > 0 && !session.running {
                for binding in configured_bindings(config) {
                    if !binding
                        .action
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                        || binding.bytes.contains(&0)
                    {
                        continue;
                    }
                    let bytes = binding
                        .bytes
                        .iter()
                        .map(u8::to_string)
                        .collect::<Vec<_>>()
                        .join(",");
                    record.push_str(&format!("{bytes}:{} ", binding.action));
                }
            }
            record
        }
        Some("insert" | "snippet") if !session.running => {
            if msg["expectedBuffer"]
                .as_str()
                .is_some_and(|b| b != session.buffer)
                || session.buffer.contains(['\n', '\r'])
            {
                return Ok(());
            }
            let position = session
                .buffer
                .encode_utf16()
                .take(session.cursor as usize)
                .filter(|v| !(0xdc00..=0xdfff).contains(v))
                .count();
            let payload = if msg["kind"] == "snippet" {
                if position != session.buffer.chars().count() {
                    return Ok(());
                }
                msg["payload"].as_str().unwrap_or_default().to_owned()
            } else {
                let Some(edit) = guarded_edit(
                    &session.buffer,
                    position,
                    msg["text"].as_str().unwrap_or_default(),
                ) else {
                    return Ok(());
                };
                edit
            };
            if payload.chars().any(|c| c.is_control() && c != '\n') {
                return Ok(());
            }
            let token = msg["usageToken"].as_str().unwrap_or("-");
            format!("edit|{revision}|{token}|{}", payload.replace('\n', "\x1e"))
        }
        _ => return Ok(()),
    };
    session
        .writer
        .send_frame(
            format!("{record}\n").as_bytes(),
            crate::input_safety::IO_BUDGET,
        )
        .map_err(|e| e.to_string())
}
