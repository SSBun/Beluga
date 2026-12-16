use super::replica::{Result, Values};
use crate::{
    app::{extensions, notify, snippets, write_json, Store},
    shortcuts::Shortcuts,
};
use serde_json::{json, Value};
use std::sync::Arc;
use tauri::{AppHandle, Emitter};

pub const GROUPS: [&str; 4] = ["general", "shortcuts", "snippets", "extensions"];
const PREFS: [&str; 3] = [
    "ui.language",
    "autocomplete.scheme",
    "autocomplete.documentation",
];

// Absent defaults on a new Mac must not supersede explicit remote preferences.
fn general(settings: &Value) -> Result<Values> {
    if !settings.is_object() {
        return Err("invalid");
    }
    Ok(PREFS
        .iter()
        .filter_map(|&k| settings.get(k).map(|v| (k.to_owned(), v.clone())))
        .collect())
}
fn shortcuts(options: &Value) -> Result<Values> {
    if !options.is_object() {
        return Err("invalid");
    }
    let keys = Shortcuts::from_options(options);
    if keys.keys() == ["G", "R", "Xn"] {
        return Ok(Values::new());
    }
    Ok([("shortcuts".into(), json!(keys))].into())
}
fn global(group: &str, row: &Value) -> bool {
    if group == "snippets" {
        row.get("project") == Some(&Value::Null)
    } else {
        row["project"] == ""
    }
}
fn identity<'a>(group: &str, row: &'a Value) -> Result<&'a str> {
    (if group == "snippets" {
        &row["id"]
    } else {
        &row["rule"]["name"]
    })
    .as_str()
    .ok_or("invalid")
}
fn selected(group: &str, rows: &Value) -> Result<Values> {
    rows.as_array()
        .ok_or("invalid")?
        .iter()
        .filter(|r| global(group, r))
        .map(|r| Ok((identity(group, r)?.to_owned(), r.clone())))
        .collect()
}
fn rows(state: &Store, group: &str) -> Result<Value> {
    match group {
        "snippets" => Ok(json!(state
            .snippets
            .read(&state.dir)
            .map_err(|_| "invalid")?
            .as_ref())),
        "extensions" => Ok(json!(state
            .extensions
            .read(&state.dir)
            .map_err(|_| "invalid")?
            .as_ref())),
        _ => Err("invalid"),
    }
}
pub fn capture(state: &Store, group: &str) -> Result<Values> {
    match group {
        "general" => {
            let settings = state.settings.lock();
            let path = state.dir.join("settings.json");
            if path.try_exists().map_err(|_| "folder")? {
                let disk: Value =
                    serde_json::from_slice(&super::replica::read(&path)?).map_err(|_| "invalid")?;
                if general(&disk)? != general(&settings)? {
                    return Err("changed");
                }
            }
            general(&settings)
        }
        "shortcuts" => shortcuts(&state.history.lock().options),
        _ => selected(group, &rows(state, group)?),
    }
}

pub fn apply(
    app: &AppHandle,
    state: &Store,
    group: &str,
    before: &Values,
    after: Values,
) -> Result<()> {
    if before == &after {
        return Ok(());
    }
    match group {
        "general" => {
            let mut settings = state.settings.lock();
            if general(&settings)? != *before {
                return Err("changed");
            }
            let mut next = settings.clone();
            for k in PREFS {
                next.as_object_mut().ok_or("invalid")?.remove(k);
            }
            for (k, v) in after {
                let ok = match k.as_str() {
                    "ui.language" => v.as_str().is_some_and(crate::language::supported),
                    "autocomplete.scheme" => matches!(v.as_str(), Some("modern" | "classic")),
                    "autocomplete.documentation" => v.is_boolean(),
                    _ => false,
                };
                if !ok {
                    return Err("invalid");
                };
                next[k] = v;
            }
            write_json(state.dir.join("settings.json"), &next).map_err(|_| "folder")?;
            *settings = next.clone();
            drop(settings);
            notify(
                app,
                "settingsChangedNotification",
                json!({"jsonBlob":next.to_string()}),
            );
            let _ = app.emit("app-language-changed", ());
            let _ = app.emit_to("main", "completion-scheme-changed", ());
        }
        "shortcuts" => {
            let mut history = state.history.lock();
            if shortcuts(&history.options)? != *before {
                return Err("changed");
            }
            let keys = if after.is_empty() {
                Shortcuts::from_options(&json!({}))
            } else {
                serde_json::from_value::<Shortcuts>(
                    after.get("shortcuts").ok_or("invalid")?.clone(),
                )
                .map_err(|_| "invalid")?
            };
            if !keys.valid() || after.len() > 1 {
                return Err("invalid");
            }
            let mut next = history.options.clone();
            next["shortcut"] = json!(keys.history);
            next["shortcuts"] = json!(keys);
            write_json(state.dir.join("history-options.json"), &next).map_err(|_| "folder")?;
            history.options = next;
        }
        _ => {
            let old = rows(state, group)?;
            if selected(group, &old)? != *before {
                return Err("changed");
            }
            let mut pending = after;
            for (k, row) in &pending {
                if !global(group, row) || identity(group, row)? != k {
                    return Err("invalid");
                }
            }
            let mut output = vec![];
            for row in old.as_array().ok_or("invalid")? {
                if !global(group, row) {
                    output.push(row.clone());
                } else if let Some(value) = pending.remove(identity(group, row)?) {
                    output.push(value);
                }
            }
            output.extend(pending.into_values());
            if group == "snippets" {
                super::replica::preserve_project_ids(&mut output);
            }
            let data = Value::Array(output);
            if group == "snippets" {
                let items: Vec<snippets::Snippet> =
                    serde_json::from_value(data.clone()).map_err(|_| "invalid")?;
                snippets::validate(&items).map_err(|_| "invalid")?;
                let mut cache = state.snippets.0.lock();
                if json!(cache.as_deref()) != old {
                    return Err("changed");
                }
                write_json(state.dir.join("snippets.json"), &data).map_err(|_| "folder")?;
                *cache = Some(Arc::new(items));
            } else {
                if serde_json::to_vec_pretty(&data)
                    .map_err(|_| "invalid")?
                    .len()
                    > 2_097_152
                {
                    return Err("size");
                }
                let items: Vec<extensions::Extension> =
                    serde_json::from_value(data.clone()).map_err(|_| "invalid")?;
                extensions::validate(&items).map_err(|_| "invalid")?;
                let mut cache = state.extensions.0.lock();
                if json!(cache.as_deref()) != old {
                    return Err("changed");
                }
                write_json(state.dir.join("extensions.json"), &data).map_err(|_| "folder")?;
                *cache = Some(Arc::new(items));
            }
            let _ = app.emit_to("autocomplete", &format!("{group}-changed"), ());
        }
    }
    Ok(())
}
