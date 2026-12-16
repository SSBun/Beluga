use super::{write_json, Store};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::HashSet, fs, io::Write, os::unix::fs::OpenOptionsExt, path::Path, sync::Arc,
};
use tauri::{Emitter, Manager};

#[derive(Clone, Serialize, Deserialize, Copy)]
#[serde(rename_all = "lowercase")]
enum Source {
    Files,
    Folders,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Rule {
    name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    description: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    subcommands: Vec<Rule>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    options: Vec<Rule>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    suggestions: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<Source>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Extension {
    enabled: bool,
    project: String,
    directory: bool,
    rule: Rule,
}

fn token(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 256
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_./:@+-".contains(&c))
}
impl Rule {
    // Let the parser recognize custom syntax before a bundled spec can
    // interpret it as another executable. Values stay in the native provider.
    fn grammar(&self) -> Value {
        let commands = self
            .subcommands
            .iter()
            .map(Rule::grammar)
            .collect::<Vec<_>>();
        let flags = self.options.iter().map(|opt| {
            let value = (!opt.suggestions.is_empty() || opt.source.is_some()).then_some(opt.name.as_str());
            json!({"name":[opt.name],"description":opt.description,"value":value,"equals":false})
        }).collect::<Vec<_>>();
        json!({"name":self.name,"description":self.description,"commands":commands,"flags":flags})
    }

    fn valid(&self, depth: usize, count: &mut usize) -> bool {
        *count += 1 + self.suggestions.len();
        let mut names = HashSet::new();
        depth <= 6
            && *count <= 8192
            && !matches!(
                self.name.as_str(),
                "__proto__" | "constructor" | "prototype"
            )
            && token(&self.name)
            && self.description.len() <= 512
            && !self.description.chars().any(char::is_control)
            && self
                .suggestions
                .iter()
                .all(|s| token(s) && names.insert(s.as_str()))
            && self
                .options
                .iter()
                .all(|o| o.options.is_empty() && o.subcommands.is_empty())
            && self
                .subcommands
                .iter()
                .chain(&self.options)
                .all(|r| names.insert(&r.name) && r.valid(depth + 1, count))
    }
}
pub(super) fn validate(items: &[Extension]) -> Result<(), String> {
    let mut keys = HashSet::new();
    let mut count = 0;
    for item in items {
        if !item.project.is_empty()
            && (!Path::new(&item.project).is_absolute()
                || item.project.len() > 4096
                || item.project.chars().any(char::is_control)
                || Path::new(&item.project)
                    .components()
                    .any(|c| c == std::path::Component::ParentDir))
        {
            return Err("absoluteProject".into());
        }
        if !keys.insert((Path::new(&item.project), &item.rule.name)) {
            return Err("extDuplicate".into());
        }
        if !item.rule.valid(0, &mut count) {
            return Err("extInvalid".into());
        }
    }
    Ok(())
}

#[derive(Default)]
pub(super) struct Repository(pub(super) Mutex<Option<Arc<Vec<Extension>>>>);
impl Repository {
    pub(super) fn read(&self, dir: &Path) -> Result<Arc<Vec<Extension>>, String> {
        let mut cache = self.0.lock();
        if let Some(items) = &*cache {
            return Ok(items.clone());
        }
        let items: Vec<Extension> = match fs::read(dir.join("extensions.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| "extStorage")?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(_) => return Err("extStorage".into()),
        };
        validate(&items)?;
        let items = Arc::new(items);
        *cache = Some(items.clone());
        Ok(items)
    }

    pub(super) fn ssh_rule(&self, dir: &Path, command: &str) -> Option<Value> {
        let items = self.read(dir).ok()?;
        let item = items.iter().find(|entry| {
            entry.enabled && entry.project.is_empty() && entry.rule.name == command
        })?;
        Some(json!({"rule": item.rule}))
    }

    pub(super) fn candidates(
        &self,
        dir: &Path,
        cwd: &Path,
        input: &str,
    ) -> Result<Vec<Value>, String> {
        let items = self.read(dir)?;
        if items.is_empty() || !input.split(' ').filter(|s| !s.is_empty()).all(token) {
            return Ok(vec![]);
        }
        let (base, prefix) = input.rsplit_once(' ').unwrap_or(("", input));
        let mut words = base.split_whitespace();
        let mut matches = items
            .iter()
            .filter(|e| e.enabled && (e.project.is_empty() || cwd.starts_with(&e.project)))
            .collect::<Vec<_>>();
        matches.sort_by_key(|e| std::cmp::Reverse(Path::new(&e.project).components().count()));
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        let mut push = |name: &str, description: &str| {
            if out.len() < 200
                && name.starts_with(prefix)
                && name != prefix
                && seen.insert(name.to_owned())
            {
                out.push(json!({"name":name,"description":description,"priority":95}));
            }
        };
        let Some(command) = words.next() else {
            if !prefix.is_empty() {
                for e in matches {
                    push(&e.rule.name, &e.rule.description)
                }
            }
            return Ok(out);
        };
        let Some(ext) = matches.into_iter().find(|e| e.rule.name == command) else {
            return Ok(out);
        };
        let mut node = &ext.rule;
        let mut argument = None;
        for word in words {
            if argument.take().is_some() {
                continue;
            }
            if let Some(next) = node.subcommands.iter().find(|r| r.name == word) {
                node = next;
            } else if let Some(opt) = node
                .options
                .iter()
                .chain(&ext.rule.options)
                .find(|r| r.name == word)
            {
                if !opt.suggestions.is_empty() || opt.source.is_some() {
                    argument = Some(opt)
                }
            } else if word.starts_with('-') {
                return Ok(out);
            }
        }
        if argument.is_none() {
            for r in node
                .subcommands
                .iter()
                .chain(&node.options)
                .chain(&ext.rule.options)
            {
                push(&r.name, &r.description)
            }
        }
        let current = argument.unwrap_or(node);
        for value in &current.suggestions {
            push(value, &current.description)
        }
        if let Some(source) = current.source.filter(|_| ext.directory) {
            // Only enumerate immediate entries. Never follow links or read file contents.
            for entry in fs::read_dir(cwd).into_iter().flatten().take(512).flatten() {
                let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                    continue;
                };
                if !token(&name) || name.starts_with(['.', '-']) {
                    continue;
                }
                let Ok(kind) = entry.file_type() else {
                    continue;
                };
                if match source {
                    Source::Files => kind.is_file(),
                    Source::Folders => kind.is_dir(),
                } {
                    push(&name, &current.description)
                }
            }
        }
        Ok(out)
    }
}

#[tauri::command]
pub(super) fn extensions(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    action: String,
    data: Option<Value>,
    expected: Option<Value>,
) -> Result<Value, String> {
    let state = app.state::<Store>();
    let repo = &state.extensions;
    if window.label() == "autocomplete" && action == "scopes" {
        let items = repo.read(&state.dir)?;
        return Ok(Value::Array(
            items
                .iter()
                .filter(|e| e.enabled)
                .map(|e| {
                    let project: std::path::PathBuf = Path::new(&e.project).components().collect();
                    json!([e.rule.name, project, e.rule.grammar()])
                })
                .collect(),
        ));
    }
    if window.label() != "main" {
        return Err("extStorage".into());
    }
    let stored = repo.read(&state.dir)?;
    match action.as_str() {
        "list" => Ok(json!(stored.as_ref())),
        "save" => {
            let data = data.ok_or("extInvalid")?;
            if data.to_string().len() > 2_097_152 {
                return Err("extInvalid".into());
            }
            let items: Vec<Extension> = serde_json::from_value(data).map_err(|_| "extInvalid")?;
            validate(&items)?;
            let normalized = json!(items);
            if serde_json::to_vec_pretty(&normalized)
                .map_err(|_| "extInvalid")?
                .len()
                > 2_097_152
            {
                return Err("extInvalid".into());
            }
            let mut cache = repo.0.lock();
            if expected.as_ref() != Some(&json!(cache.as_deref())) { return Err("extStorage".into()); }
            write_json(state.dir.join("extensions.json"), &normalized).map_err(|_| "extStorage")?;
            *cache = Some(Arc::new(items));
            drop(cache);
            let _ = app.emit_to("autocomplete", "extensions-changed", ());
            Ok(normalized)
        }
        "export" => {
            let index = data.and_then(|v| v.as_u64()).ok_or("extInvalid")?;
            let rule = &stored.get(index as usize).ok_or("extInvalid")?.rule;
            let path = app
                .path()
                .download_dir()
                .map_err(|_| "extStorage")?
                .join(format!("Beluga-Extensions-{}.json", uuid::Uuid::new_v4()));
            let mut file = fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .mode(0o600)
                .open(&path)
                .map_err(|_| "extStorage")?;
            file.write_all(&serde_json::to_vec_pretty(rule).map_err(|_| "extStorage")?)
                .map_err(|_| "extStorage")?;
            Ok(json!(path))
        }
        _ => Err("extInvalid".into()),
    }
}
