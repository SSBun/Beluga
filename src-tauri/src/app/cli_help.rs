mod parse;
use super::{ensure_main, terminal_binary, write_json, Store};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{collections::BTreeMap, path::Path, time::Duration};
use tauri::{Emitter, Manager};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Entry {
    path: String,
    flags: Vec<parse::Flag>,
    #[serde(default)]
    commands: Vec<parse::Command>,
}
type Registry = BTreeMap<String, Entry>;
static EDIT: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn command_name(path: &str) -> Result<&str, &'static str> {
    let file = Path::new(path);
    let name = file
        .file_name()
        .and_then(|v| v.to_str())
        .ok_or("cliHelpPath")?;
    if !file.is_absolute()
        || path.chars().any(char::is_control)
        || name.len() > 96
        || !name.starts_with(|c: char| c.is_ascii_alphanumeric())
        || !name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_.+-".contains(&c))
    {
        return Err("cliHelpPath");
    }
    Ok(name)
}

fn load(file: &Path) -> Result<Registry, &'static str> {
    let bytes = match std::fs::read(file) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Registry::new()),
        Err(_) => return Err("cliHelpStorage"),
    };
    let entries: Registry = serde_json::from_slice(&bytes).map_err(|_| "cliHelpStorage")?;
    for (name, entry) in &entries {
        if command_name(&entry.path) != Ok(name.as_str())
            || !parse::valid_tree(&entry.flags, &entry.commands, 0)
        {
            return Err("cliHelpStorage");
        }
    }
    Ok(entries)
}

pub(super) fn palette(dir: &Path) -> Vec<(String, String)> {
    fn collect(prefix: &str, children: &[parse::Command], out: &mut Vec<(String, String)>) {
        for child in children {
            let command = format!("{prefix} {}", child.name);
            out.push((command.clone(), child.description.clone()));
            collect(&command, &child.commands, out);
        }
    }
    let mut out = Vec::new();
    for (name, entry) in load(&dir.join("cli-help.json")).unwrap_or_default() {
        out.push((name.clone(), String::new()));
        collect(&name, &entry.commands, &mut out);
    }
    out
}

#[tauri::command]
pub(super) async fn cli_help(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    action: String,
    path: Option<String>,
    subcommands: Option<Vec<String>>,
) -> Result<Registry, &'static str> {
    let state = app.state::<Store>();
    let file = state.dir.join("cli-help.json");
    if action == "list" && matches!(window.label(), "main" | "autocomplete") {
        return load(&file);
    }
    ensure_main(&window).map_err(|_| "cliHelpPath")?;
    let _lock = EDIT.lock().await;
    let mut entries = load(&file)?;
    let path = path.ok_or("cliHelpPath")?;
    let name = command_name(&path)?.to_owned();
    if entries.get(&name).is_some_and(|old| old.path != path) {
        return Err("cliHelpConflict");
    }
    match action.as_str() {
        "remove" => {
            entries.remove(&name);
        }
        "read" => {
            if !Path::new(&path).is_file() {
                return Err("cliHelpPath");
            }
            let mut arguments = subcommands.unwrap_or_default();
            let depth = arguments.len();
            if depth > parse::MAX_DEPTH {
                return Err("cliHelpPath");
            }
            let entry = entries.entry(name).or_insert_with(|| Entry {
                path: path.clone(),
                flags: vec![],
                commands: vec![],
            });
            let (mut flags, mut children) = (&mut entry.flags, &mut entry.commands);
            // Only accept paths discovered by a previous, explicit help read.
            for token in &arguments {
                let child = children
                    .iter_mut()
                    .find(|cmd| &cmd.name == token)
                    .ok_or("cliHelpPath")?;
                flags = &mut child.flags;
                children = &mut child.commands;
            }
            arguments.push("--help".into());
            let helper = terminal_binary(&app).map_err(|_| "cliHelpFailed")?;
            let request = json!({"executable":path,"arguments":arguments,"workingDirectory":"/",
                "env":[{"key":"NO_COLOR","value":"1"},{"key":"PAGER","value":"cat"},{"key":"TERM","value":"dumb"}]});
            let output = crate::process_guard::run(
                &request,
                &helper,
                &state.generators,
                Duration::from_secs(3),
            )
            .await
            .map_err(|_| "cliHelpFailed")?;
            if output["exitCode"] != 0 {
                return Err("cliHelpFailed");
            }
            if !["stdout", "stderr"].iter().any(|key| {
                parse::refresh(
                    output[*key].as_str().unwrap_or_default(),
                    flags,
                    children,
                    depth,
                )
            }) {
                return Err("cliHelpEmpty");
            }
        }
        _ => return Err("cliHelpPath"),
    }
    write_json(file, &json!(entries)).map_err(|_| "cliHelpStorage")?;
    let _ = app.emit_to("autocomplete", "cli-help-changed", ());
    Ok(entries)
}
