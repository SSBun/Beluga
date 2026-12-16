use super::{prediction, project, search, History, Store};
use crate::app::{cli_help, snippets};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
    time::Duration,
};

struct Item {
    command: String,
    detail: String,
    source: u8,
    hits: Vec<usize>,
    score: i32,
    template: Option<String>,
}

impl Item {
    fn view(&self) -> Value {
        let mut hash = DefaultHasher::new();
        self.template.hash(&mut hash);
        json!({"source":self.source,"command":self.command,"detail":self.detail,
            "hits":self.hits,"favorite":self.source==2,"version":hash.finish().to_string()})
    }
}

// Source numbers correspond to the terminal's F2 selector. Keep the default
// view diverse even if one source has hundreds of matching commands.
fn collect(
    state: &Store,
    session: &str,
    cwd: &Path,
    policy: &History,
    scope: u64,
    query: &str,
) -> Vec<Item> {
    let mut items = vec![];
    let mut seen = HashSet::new();
    let enabled = |source: u8| scope == 0 || scope == u64::from(source);
    let mut add = |source: u8, command: String, detail: String, template: Option<String>| {
        if command.is_empty() || command.chars().any(char::is_control) {
            return;
        }
        let (hits, score) = if let Some(hits) = search::matches(&command, query) {
            let score = match (hits.first(), hits.last()) {
                (Some(&start), Some(&end)) => {
                    500 + 150 * i32::from(start == 0)
                        + 200 * i32::from(command.eq_ignore_ascii_case(query))
                        - (end + 1 - hits.len()).min(300) as i32
                }
                _ => 0,
            };
            (hits, score)
        } else if search::matches(&detail, query).is_some() {
            (vec![], 100)
        } else {
            return;
        };
        if !seen.insert((template.is_some(), command.clone())) {
            return;
        }
        items.push(Item {
            command,
            detail,
            source,
            hits,
            score,
            template,
        });
    };
    if policy.predicts() && enabled(1) {
        if let Ok(start) = std::fs::read_to_string(
            state
                .dir
                .join("sessions")
                .join(session)
                .join("history-start"),
        ) {
            if let Some(cmd) = prediction::lookup(state, session, &start, cwd.to_str()) {
                add(1, cmd, String::new(), None);
            }
        }
    }
    if enabled(3) {
        let base = project::root(cwd);
        let runner =
            if base.join("pnpm-lock.yaml").exists() || base.join("pnpm-workspace.yaml").exists() {
                "pnpm"
            } else if base.join("yarn.lock").exists() {
                "yarn"
            } else {
                "npm"
            };
        for row in project::items(cwd, "npm run ") {
            if let Some(name) = row["name"].as_str() {
                add(3, format!("{runner} run {name}"), String::new(), None);
            }
        }
    }
    if enabled(4) {
        for row in state
            .snippets
            .scoped(&state.dir, cwd, "", 1000)
            .unwrap_or_default()
        {
            if let (Some(trigger), Some(template)) =
                (row["name"].as_str(), row["template"].as_str())
            {
                add(
                    4,
                    trigger.into(),
                    row["title"].as_str().unwrap_or_default().into(),
                    Some(template.into()),
                );
            }
        }
    }
    if enabled(5) {
        for (cmd, detail) in cli_help::palette(&state.dir) {
            add(5, cmd, detail, None);
        }
    }
    if policy.readable() && (enabled(2) || enabled(6)) {
        if let Ok(db) = Connection::open_with_flags(
            state.dir.join("history.sqlite"),
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
        ) {
            let _ = db.busy_timeout(Duration::from_millis(50));
            for (source,sql) in [
                (2,"SELECT command,exit_code,start_time FROM history WHERE favorite=1 ORDER BY rowid DESC LIMIT 512"),
                (6,"SELECT command,exit_code,start_time FROM history ORDER BY rowid DESC LIMIT 1000"),
            ] {
                if !enabled(source) {continue;}
                let cutoff = if policy.days()==0 {0} else {chrono::Utc::now().timestamp()-policy.days()*86400};
                let Ok(mut statement) = db.prepare(sql) else {continue};
                let Ok(mut rows) = statement.query([]) else {continue};
                let mut unique = HashSet::new();
                while let Ok(Some(row)) = rows.next() {
                    if row.get::<_,i64>(1).ok()==Some(127) || row.get::<_,i64>(2).unwrap_or_default()<cutoff {continue;}
                    let Ok(command) = row.get::<_,String>(0) else {continue};
                    let cmd = command.trim_end_matches(' ');
                    if unique.insert(cmd.to_owned()) && policy.allowed(cmd) {add(source,cmd.into(),String::new(),None);}
                }
            }
        }
    }
    items.sort_by_key(|item| -item.score);
    if scope == 0 && query.is_empty() {
        let mut offsets = [0; 7];
        for item in &mut items {
            let i = item.source as usize;
            item.score = offsets[i] * 7 + i as i32;
            offsets[i] += 1;
        }
        items.sort_by_key(|item| item.score);
    }
    items
}

pub(super) fn request(
    state: &Store,
    session: &str,
    cwd: &Path,
    req: &Value,
    policy: &History,
) -> Result<Value, Box<dyn std::error::Error>> {
    let query = req["query"].as_str().ok_or("Missing query")?;
    let scope = req["scope"].as_u64().unwrap_or_default();
    let revision = policy.revision;
    if query.len() > 512 || scope > 6 || state.focused.lock().get(session) == Some(&false) {
        return Err("Invalid palette request".into());
    }
    let items = collect(state, session, cwd, policy, scope, query);
    if state.history.lock().revision != revision {
        return Err("History changed".into());
    }
    match req["action"].as_str() {
        Some("search") => {
            let offset = req["offset"].as_u64().unwrap_or_default() as usize;
            let page: Vec<_> = items.iter().skip(offset).take(24).map(Item::view).collect();
            Ok(json!({"revision":revision,"items":page}))
        }
        Some("select") if req["revision"] == revision => {
            let item = items
                .iter()
                .find(|i| {
                    i.command.as_str() == req["item"]["command"].as_str().unwrap_or_default()
                        && i.view() == req["item"]
                })
                .ok_or("Selection changed")?;
            let mut view = item.view();
            if let Some(template) = &item.template {
                let payload = snippets::expand_for_palette(template, cwd)?;
                view["command"] = json!(payload.lines().next());
                view["payload"] = json!(payload);
            }
            Ok(json!({"revision":revision,"items":[view]}))
        }
        _ => Err("Invalid selection".into()),
    }
}
