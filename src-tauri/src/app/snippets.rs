mod template;
use super::{write_json, Store};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::Arc;
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    io::Write,
    os::unix::fs::OpenOptionsExt,
    path::{Path, PathBuf},
};
use tauri::{Emitter, Manager};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Snippet {
    id: String,
    name: String,
    trigger: String,
    template: String,
    project: Option<PathBuf>,
    enabled: bool,
}

#[derive(Default)]
pub(super) struct Repository(pub(super) Mutex<Option<Arc<Vec<Snippet>>>>);

pub(super) fn validate(items: &[Snippet]) -> Result<(), String> {
    if items.len() > 1000 {
        return Err("A maximum of 1,000 snippets is supported.".into());
    }
    let mut ids = HashSet::new();
    let mut keys = HashSet::new();
    for item in items {
        if item.id.is_empty()
            || item.id.len() > 80
            || !ids.insert(&item.id)
            || item.name.trim().is_empty()
            || item.name.len() > 256
            || item.name.chars().any(char::is_control)
        {
            return Err("Check the snippet name and unique ID.".into());
        }
        if item.trigger.is_empty()
            || item.trigger.len() > 64
            || !item
                .trigger
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
        {
            return Err(
                "Use letters A–Z, numbers, dots, hyphens or underscores in triggers.".into(),
            );
        }
        if let Some(path) = &item.project {
            if !path.is_absolute()
                || path.parent().is_none()
                || path
                    .components()
                    .any(|p| matches!(p, std::path::Component::ParentDir))
                || path.to_string_lossy().chars().any(char::is_control)
            {
                return Err("Choose an absolute project folder path.".into());
            }
        }
        if !keys.insert((&item.project, &item.trigger)) {
            return Err(format!(
                "Duplicate trigger in the same scope: {}",
                item.trigger
            ));
        }
        template::expand(&item.template, None)?;
        if item.template.len() > 4096
            || item.template.replace("${0}", "").trim().is_empty()
            || item.template.matches("${0}").count() > 1
            || item.template.contains("{cursor}")
            || item
                .template
                .chars()
                .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
        {
            return Err("Use a single-line command with at most one ${0} cursor marker and no control characters.".into());
        }
    }
    Ok(())
}

impl Repository {
    pub(super) fn read(&self, dir: &Path) -> Result<Arc<Vec<Snippet>>, String> {
        let mut cache = self.0.lock();
        if let Some(items) = cache.as_ref() {
            return Ok(items.clone());
        }
        let items: Vec<Snippet> = match fs::read(dir.join("snippets.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| e.to_string())?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![],
            Err(e) => return Err(e.to_string()),
        };
        validate(&items)?;
        let items = Arc::new(items);
        *cache = Some(items.clone());
        Ok(items)
    }
    pub(super) fn candidates(
        &self,
        dir: &Path,
        cwd: &Path,
        input: &str,
    ) -> Result<Vec<Value>, String> {
        self.scoped(dir, cwd, input, 30)
    }

    pub(super) fn scoped(&self, dir: &Path, cwd: &Path, input: &str, limit: usize) -> Result<Vec<Value>, String> {
        let mut selected = BTreeMap::new();
        let items = self.read(dir)?;
        for item in items.iter() {
            if !item.enabled
                || !item.trigger.starts_with(input)
                || item.project.as_ref().is_some_and(|p| !cwd.starts_with(p))
            {
                continue;
            }
            let depth = item.project.as_ref().map_or(0, |p| p.components().count());
            let key = item.trigger.as_str();
            if selected.get(&key).is_none_or(|(prior, _)| depth > *prior) {
                selected.insert(key, (depth, item));
            }
        }
        let mut rows = selected
            .into_values()
            .take(limit)
            .map(|(_, s)| json!({"name":s.trigger,"title":s.name,"template":s.template}))
            .collect::<Vec<_>>();
        rows.sort_by_key(|r| r["name"] != input);
        Ok(rows)
    }
}

pub(super) fn expand_for_palette(template: &str, cwd: &Path) -> Result<String, String> {
    template::expand(template, Some(cwd))
}

#[tauri::command]
pub(super) async fn apply_snippet(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    session: String,
    input: String,
    trigger: String,
    template: String,
) -> Result<(), String> {
    let state = app.state::<Store>();
    if window.label() != "autocomplete"
        || !state.enabled()
        || input.is_empty()
        || !trigger.starts_with(&input)
    {
        return Err("Inactive snippet".into());
    }
    let current = super::selected_session(&state, &json!({"terminalSessionId":session}))?;
    if !current.snippet_ready {
        return Err("Open a new terminal session to use advanced snippets.".into());
    }
    if current.running
        || current.buffer != input
        || super::session_caret(&state, &session).is_none()
    {
        return Err("Terminal changed".into());
    }
    let cwd = PathBuf::from(
        current.context["currentWorkingDirectory"]
            .as_str()
            .ok_or("Missing directory")?,
    );
    if !state
        .snippets
        .candidates(&state.dir, &cwd, &trigger)?
        .iter()
        .any(|s| s["name"] == trigger && s["template"] == template)
    {
        return Err("Snippet changed".into());
    }
    let payload =
        tauri::async_runtime::spawn_blocking(move || template::expand(&template, Some(&cwd)))
            .await
            .map_err(|e| e.to_string())??;
    let latest = super::selected_session(&state, &json!({"terminalSessionId":session}))?;
    if !state.enabled()
        || !latest.snippet_ready
        || latest.running
        || latest.buffer != input
        || latest.context["currentWorkingDirectory"] != current.context["currentWorkingDirectory"]
        || super::session_caret(&state, &session).is_none()
    {
        return Err("Terminal changed".into());
    }
    state.usage.send(
        &session,
        &latest,
        json!({"kind":"snippet","expectedBuffer":input,"payload":payload}),
        Some("snippet"),
    )
}

#[tauri::command]
pub(super) fn snippets(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    action: String,
    items: Option<Vec<Snippet>>,
    expected: Option<Value>,
) -> Result<Value, String> {
    if window.label() != "main" {
        return Err("Settings window required".into());
    }
    let state = app.state::<Store>();
    let repository = &state.snippets;
    let stored = repository.read(&state.dir)?;
    match action.as_str() {
        "list" => Ok(json!(stored.as_ref())),
        "save" => {
            let next = items.ok_or("Missing snippets")?;
            validate(&next)?;
            let data = json!(next);
            let mut cache = repository.0.lock();
            if expected.as_ref() != Some(&json!(cache.as_deref())) { return Err("Stale snippet revision".into()); }
            write_json(state.dir.join("snippets.json"), &data)?;
            *cache = Some(Arc::new(next));
            drop(cache);
            let _ = app.emit_to("autocomplete", "snippets-changed", ());
            Ok(data)
        }
        "export" => {
            let dir = app.path().download_dir().map_err(|e| e.to_string())?;
            let file = dir.join(format!(
                "Beluga-Snippets-{}.json",
                &uuid::Uuid::new_v4().to_string()[..8]
            ));
            let bytes = serde_json::to_vec_pretty(stored.as_ref()).map_err(|e| e.to_string())?;
            let mut output = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&file)
                .map_err(|e| e.to_string())?;
            output.write_all(&bytes).map_err(|e| e.to_string())?;
            Ok(json!(file))
        }
        _ => Err("Unknown snippet action".into()),
    }
}
