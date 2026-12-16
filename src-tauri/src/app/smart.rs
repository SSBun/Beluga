use super::{write_json, Store};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    sync::LazyLock,
};
use tauri::{Emitter, Manager};
pub(super) mod project;
mod palette;
pub(super) mod prediction;
pub(super) mod search;

#[derive(Clone)]
pub(super) struct History {
    path: PathBuf,
    pub(super) options: Value,
    private: bool,
    revision: u64,
}

static SECRET: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"(?i)(password|passwd|token|secret|api[-_]?key|authorization|bearer\s|private[-_ ]?key|://[^/ ]+:[^/ ]+@|\b(sk-|gh[pousr]_|AKIA)[a-z0-9_-]{8,}|(?:^|\s)-p\S+|--pass(?:\s|=))").unwrap()
});

impl History {
    pub(super) fn open(dir: &Path, db: &Connection) -> Self {
        let path = dir.join("history-options.json");
        let options = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice::<Value>(&bytes).unwrap_or(Value::Null),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                json!({"record":true,"smart":true,"days":0,"exclude":""})
            }
            _ => Value::Null,
        };
        db.execute_batch("CREATE INDEX IF NOT EXISTS history_time ON history(start_time); CREATE TABLE IF NOT EXISTS history_choices(command TEXT PRIMARY KEY, uses INTEGER NOT NULL);").expect("history schema");
        for (name, definition) in [
            ("favorite", "INTEGER NOT NULL DEFAULT 0"),
            ("duration_ms", "INTEGER"),
            ("execution_start", "TEXT"),
            ("prediction_prev", "TEXT"),
            ("prediction_feedback", "INTEGER"),
        ] {
            let exists: bool = db.query_row(
                "SELECT EXISTS(SELECT 1 FROM pragma_table_info('history') WHERE name=?1)",
                [name], |row| row.get(0),
            ).expect("history columns");
            if !exists {
                db.execute_batch(&format!("ALTER TABLE history ADD COLUMN {name} {definition}"))
                    .expect("history migration");
            }
        }
        db.execute_batch("CREATE INDEX IF NOT EXISTS palette_favorites ON history(favorite) WHERE favorite=1;
            CREATE INDEX IF NOT EXISTS prediction_session ON history(session_id,execution_start);
            CREATE INDEX IF NOT EXISTS prediction_source ON history(command) WHERE prediction_prev IS NOT NULL;
            CREATE INDEX IF NOT EXISTS prediction_next ON history(session_id,prediction_prev) WHERE prediction_prev IS NOT NULL;").expect("prediction indexes");
        let history = Self {
            path,
            options,
            private: false,
            revision: 0,
        };
        let _ = history.prune(db);
        history
    }
    pub(super) fn readable(&self) -> bool {
        !self.private && self.options["record"] == true && self.options["smart"] == true
    }
    pub(super) fn predicts(&self) -> bool {
        self.readable() && self.options["predict"] != false
    }
    fn allowed(&self, command: &str) -> bool {
        !self.private
            && self.options["record"] == true
            && !command.trim().is_empty()
            && command.len() <= 4096
            && !command.starts_with(' ')
            && !command.chars().any(char::is_control)
            && !SECRET.is_match(command)
            && !self.options["exclude"]
                .as_str()
                .unwrap_or("")
                .lines()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .any(|s| command.contains(s))
    }
    fn days(&self) -> i64 {
        self.options["days"].as_i64().unwrap_or(0).clamp(0, 3650)
    }
    pub(super) fn record(&self, dir: &Path, id: &str, event: &Value) -> rusqlite::Result<()> {
        // The PTY snapshot can include blank cells up to the terminal's right edge.
        // Preserve leading spaces for the privacy check and leave the live buffer alone.
        let cmd = event["command"].as_str().unwrap_or("").trim_end();
        if !self.allowed(cmd) {
            return Ok(());
        }
        let db = Connection::open(dir.join("history.sqlite"))?;
        db.execute(
            "INSERT INTO history(command,shell,session_id,cwd,start_time,execution_start) VALUES (?1,'zsh',?2,?3,unixepoch(),?4)",
            params![cmd,id,event["cwd"].as_str().unwrap_or(""),event["started"].as_str().filter(|s| !s.is_empty())],
        )?;
        self.prune(&db)
    }
    fn prune(&self, db: &Connection) -> rusqlite::Result<()> {
        if self.days() == 0 {
            return Ok(());
        }
        if db.execute(
            "DELETE FROM history WHERE start_time < unixepoch()-?1*86400",
            [self.days()],
        )? > 0
        {
            db.execute("DELETE FROM history_choices WHERE NOT EXISTS (SELECT 1 FROM history h WHERE rtrim(h.command)=history_choices.command)",[])?;
        }
        Ok(())
    }
}

#[tauri::command]
pub(super) fn history_settings(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    action: String,
    data: Value,
    expected: Option<Value>,
) -> Result<Value, String> {
    if window.label() != "main" {
        return Err("Settings window required".into());
    }
    let state = app.state::<Store>();
    let mut h = state.history.lock();
    if action == "shortcuts" || action == "saveShortcuts" {
        use crate::shortcuts::Shortcuts;
        if action == "saveShortcuts" {
            if expected != Some(json!(Shortcuts::from_options(&h.options))) {
                return Err("Stale shortcut revision".into());
            }
            let keys: Shortcuts = serde_json::from_value(data).map_err(|e| e.to_string())?;
            if !keys.valid() || !h.options.is_object() {
                return Err("Invalid shortcuts or history settings".into());
            }
            let mut next = h.options.clone();
            next["shortcut"] = json!(keys.history);
            next["shortcuts"] = json!(keys);
            write_json(h.path.clone(), &next)?;
            h.options = next;
        }
        return Ok(json!(Shortcuts::from_options(&h.options)));
    }
    let mut db = Connection::open(state.dir.join("history.sqlite")).map_err(|e| e.to_string())?;
    match action.as_str() {
        "save" => {
            let keys = crate::shortcuts::Shortcuts::from_options(&h.options);
            let next = json!({"predict":data["predict"] != false,"shortcut":keys.history,"shortcuts":keys,"smart":data["smart"]==true,"record":data["record"]==true,"days":data["days"].as_i64().unwrap_or(0).clamp(0,3650),"exclude":data["exclude"].as_str().unwrap_or("")});
            write_json(h.path.clone(), &next)?;
            h.options = next;
            h.private = data["private"] == true;
            state.usage.private(h.private);
        }
        "resetPrediction" => {
            db.execute("UPDATE history SET prediction_prev=NULL, prediction_feedback=NULL WHERE prediction_prev IS NOT NULL", [])
                .map_err(|e| e.to_string())?;
        }
        "clear" | "delete" => {
            let tx = db.transaction().map_err(|e| e.to_string())?;
            if action == "clear" {
                tx.execute_batch("DELETE FROM history; DELETE FROM history_choices;")
                    .map_err(|e| e.to_string())?;
            } else {
                let cmd = data.as_str().ok_or("Missing command")?;
                for table in ["history", "history_choices"] {
                    tx.execute(
                        &format!("DELETE FROM {table} WHERE rtrim(command)=?1"),
                        [cmd],
                    )
                    .map_err(|e| e.to_string())?;
                }
            }
            tx.commit().map_err(|e| e.to_string())?;
        }
        "read" | "list" => (),
        _ => return Err("Unknown action".into()),
    }
    if !matches!(action.as_str(), "read" | "list") {
        h.revision = h.revision.wrapping_add(1);
        let _ = app.emit("history-changed", ());
    }
    if action == "save" {
        h.prune(&db).map_err(|e| e.to_string())?;
    }
    let mut recent = Vec::new();
    if !h.private && matches!(action.as_str(), "list" | "delete") {
        let mut query = db
            .prepare(
                "SELECT rtrim(command) AS normalized FROM history
             WHERE (?1=0 OR start_time>=unixepoch()-?1*86400)
               AND exit_code IS NOT 127 AND rtrim(command)<>''
             GROUP BY normalized ORDER BY MAX(start_time) DESC LIMIT 100",
            )
            .map_err(|e| e.to_string())?;
        for cmd in query
            .query_map([h.days()], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?
            .flatten()
        {
            if h.allowed(&cmd) {
                recent.push(cmd)
            }
        }
    }
    Ok(
        json!({"predict":h.options["predict"] != false,"shortcut":h.options["shortcut"].as_str().unwrap_or("R"),"record":h.options["record"]==true,"smart":h.options["smart"]==true,"days":h.days(),"exclude":h.options["exclude"].as_str().unwrap_or(""),"private":h.private,"recent":recent}),
    )
}

#[tauri::command]
pub(super) fn accept_history(
    state: tauri::State<'_, Store>,
    command: String,
) -> Result<(), String> {
    let h = state.history.lock();
    let command = command.trim_end();
    if !h.allowed(command) || h.options["smart"] != true {
        return Ok(());
    }
    Connection::open(state.dir.join("history.sqlite")).and_then(|db|db.execute("INSERT INTO history_choices SELECT ?1,1 WHERE EXISTS (SELECT 1 FROM history WHERE rtrim(command)=?1 AND exit_code IS NOT 127) ON CONFLICT(command) DO UPDATE SET uses=uses+1",[command])).map(|_|()).map_err(|e|e.to_string())
}

#[tauri::command]
pub(super) async fn smart_candidates(
    window: tauri::WebviewWindow,
    app: tauri::AppHandle,
    session: String,
    source: String,
    input: String,
) -> Result<Vec<Value>, String> {
    let state = app.state::<Store>();
    if window.label() != "autocomplete" || !state.enabled() || input.len() > 4096 {
        return Ok(Vec::new());
    }
    let cwd = state
        .sessions
        .lock()
        .get(&session)
        .and_then(|s| {
            s.context["currentWorkingDirectory"]
                .as_str()
                .map(PathBuf::from)
        })
        .filter(|p| p.is_absolute())
        .ok_or("No active directory")?;
    if source == "snippet" {
        return state.snippets.candidates(&state.dir, &cwd, &input);
    }
    if source == "project" && input.starts_with("git add ") {
        let request = json!({"executable":"/usr/bin/git", "workingDirectory":cwd,
            "arguments":["--no-optional-locks", "-c", "core.fsmonitor=false", "status", "--porcelain=v1", "--ignore-submodules=all", "--no-renames", "-z", "--", "."]});
        let response =
            super::run_process(&request, &super::terminal_binary(&app)?, &state.generators).await?;
        let root = project::root(&cwd);
        return Ok(response["stdout"]
            .as_str()
            .unwrap_or_default()
            .split('\0')
            .filter_map(|line| {
                let status = line.get(..2)?;
                let file = Path::new(line.get(3..)?)
                    .strip_prefix(cwd.strip_prefix(root).ok()?)
                    .ok()?
                    .to_str()?;
                if !project::safe_token(file) {
                    return None;
                }
                Some(json!({"name":file,"description":format!("Git · {status}"),"priority":78}))
            })
            .take(300)
            .collect());
    }
    tauri::async_runtime::spawn_blocking(move || {
        if source == "extension" {
            let state = app.state::<Store>();
            return state.extensions.candidates(&state.dir, &cwd, &input);
        }
        if source == "project" {
            return Ok(project::items(&cwd, &input));
        }
        let state = app.state::<Store>();
        let policy = state.history.lock().clone();
        if !policy.allowed(&input) || policy.options["smart"] != true {
            return Ok(Vec::new());
        }
        let db = Connection::open(state.dir.join("history.sqlite")).map_err(|e| e.to_string())?;
        let rows = ranked_history(&db, &policy, &cwd, &input).map_err(|e| e.to_string())?;
        let current = state.history.lock();
        if current.private || current.options != policy.options {
            return Ok(Vec::new());
        }
        Ok(rows)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn ranked_history(
    db: &Connection,
    policy: &History,
    cwd: &Path,
    input: &str,
) -> rusqlite::Result<Vec<Value>> {
    let root = project::root(cwd);
    let mut query = db.prepare_cached(
        "WITH recent AS (
            SELECT rtrim(command) AS command, cwd, start_time, exit_code FROM history
            WHERE (?1=0 OR start_time>=unixepoch()-?1*86400)
              AND exit_code IS NOT 127
            ORDER BY start_time DESC LIMIT 10000
         )
         SELECT r.command, count(*), unixepoch()-max(start_time),
                coalesce(max(cwd=?2),0), coalesce(max(substr(cwd||'/',1,length(?3))=?3),0),
                coalesce(c.uses,0), coalesce(avg(exit_code=0),0)
         FROM recent r LEFT JOIN history_choices c ON c.command=r.command
         WHERE instr(r.command,?4)=1 AND length(r.command)>length(?4)
         GROUP BY r.command ORDER BY max(start_time) DESC LIMIT 250",
    )?;
    let args = params![
        policy.days(),
        cwd.to_string_lossy(),
        format!("{}/", root.display()),
        input
    ];
    let mut rows = query
        .query_map(args, |r| {
            let cmd: String = r.get(0)?;
            let count: f64 = r.get(1)?;
            let age: f64 = r.get(2)?;
            let choices: f64 = r.get(5)?;
            let rank = 25. * count / (count + 4.)
                + 20. / (1. + age.max(0.) / 604800.)
                + 25. * r.get::<_, f64>(4)?
                + 12. * r.get::<_, f64>(3)?
                + 15. * choices / (choices + 1.)
                + 3. * r.get::<_, f64>(6)?;
            Ok((cmd, rank, count as usize))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    rows.retain(|(cmd, _, _)| {
        policy.allowed(cmd)
            && cmd
                .strip_prefix(input)
                .is_some_and(|suffix| !suffix.trim().is_empty())
    });
    rows.sort_by(|a, b| b.1.total_cmp(&a.1));
    Ok(rows.into_iter().take(20).map(|(name,score,n)|json!({"name":name,"description":format!("History · {n}×"),"priority":76.+score*0.23})).collect())
}
