use crate::input::{binding_bytes, Binding};
use serde_json::Value;

pub fn configured_bindings(p: &Value) -> Vec<Binding> {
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
pub fn guarded_edit(before: &str, position: usize, text: &str) -> Option<String> {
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
