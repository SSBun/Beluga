use super::{Session, Store};
use chrono::Local;
use parking_lot::Mutex;
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    path::Path,
    sync::mpsc,
    time::{Duration, Instant},
};
use tauri::Manager;
use tokio::sync::oneshot;

struct Pending {
    token: String,
    source: &'static str,
    created: Instant,
}

#[derive(Default)]
struct Tracking {
    enabled: bool,
    private: bool,
    pending: HashMap<String, Pending>,
}

enum Event {
    Insert(String, &'static str, u64),
    Settings(String, Option<bool>, oneshot::Sender<Result<Value, String>>),
    Flush(mpsc::Sender<()>),
}

pub(super) struct Usage {
    tracking: std::sync::Arc<Mutex<Tracking>>,
    worker: mpsc::Sender<Event>,
}

impl Usage {
    pub(super) fn open(dir: &Path) -> Self {
        let (worker, events) = mpsc::channel();
        let path = dir.join("usage.sqlite");
        let tracking = std::sync::Arc::new(Mutex::new(Tracking::default()));
        let shared = tracking.clone();
        // A single FIFO orders confirmed edits, pause, and clear without disk I/O on the PTY path.
        std::thread::spawn(move || {
            let db = Connection::open(path).and_then(|db| {
                db.execute_batch("PRAGMA secure_delete=ON;
                    CREATE TABLE IF NOT EXISTS daily(day TEXT, source TEXT, uses INTEGER, chars INTEGER, PRIMARY KEY(day,source));
                    CREATE TABLE IF NOT EXISTS preferences(id INTEGER PRIMARY KEY, enabled INTEGER);
                    INSERT OR IGNORE INTO preferences VALUES (1,1);")?;
                shared.lock().enabled = db.query_row("SELECT enabled FROM preferences WHERE id=1", [], |r| r.get(0))?;
                Ok(db)
            }).map_err(|e| e.to_string());
            for event in events {
                match event {
                    Event::Insert(day, source, chars) => {
                        if let Ok(db) = &db {
                            if let Err(error) = db.execute("INSERT INTO daily VALUES (?1,?2,1,?3) ON CONFLICT(day,source) DO UPDATE SET uses=uses+1, chars=chars+excluded.chars", params![day,source,chars]) {
                                eprintln!("Usage storage: {error}");
                            }
                        }
                    }
                    Event::Settings(action, enabled, reply) => {
                        let result = db
                            .as_ref()
                            .map_err(Clone::clone)
                            .and_then(|db| settings(db, &shared, &action, enabled));
                        let _ = reply.send(result);
                    }
                    Event::Flush(done) => {
                        let _ = done.send(());
                    }
                }
            }
        });
        Self { tracking, worker }
    }

    pub(super) fn private(&self, private: bool) {
        let mut tracking = self.tracking.lock();
        tracking.private = private;
        if private {
            tracking.pending.clear();
        }
    }

    pub(super) fn send(
        &self,
        id: &str,
        session: &Session,
        mut message: Value,
        source: Option<&str>,
    ) -> Result<(), String> {
        let source = match source {
            Some("command") => "command",
            Some("file") => "file",
            Some("snippet") => "snippet",
            Some("history") => "history",
            _ => return super::send(session, message),
        };
        {
            let mut tracking = self.tracking.lock();
            if tracking.enabled && !tracking.private {
                tracking
                    .pending
                    .retain(|_, p| p.created.elapsed() < Duration::from_secs(3));
                let token = uuid::Uuid::new_v4().to_string();
                message["usageToken"] = json!(token);
                tracking.pending.insert(
                    id.to_owned(),
                    Pending {
                        token,
                        source,
                        created: Instant::now(),
                    },
                );
            }
        }
        super::send(session, message)
    }

    pub(super) fn confirm(&self, id: &str, event: &Value) {
        let mut tracking = self.tracking.lock();
        let Some(entry) = tracking.pending.get(id) else {
            return;
        };
        if event["token"].as_str() != Some(&entry.token) {
            return;
        }
        let source = entry.source;
        let fresh = entry.created.elapsed() < Duration::from_secs(3);
        tracking.pending.remove(id);
        if fresh && tracking.enabled && !tracking.private {
            if let Some(chars) = event["chars"].as_u64().filter(|n| *n <= 1_048_576) {
                let _ = self.worker.send(Event::Insert(
                    Local::now().date_naive().to_string(),
                    source,
                    chars,
                ));
            }
        }
    }

    pub(super) fn flush(&self) {
        let (tx, rx) = mpsc::channel();
        if self.worker.send(Event::Flush(tx)).is_ok() {
            let _ = rx.recv_timeout(Duration::from_millis(500));
        }
    }
}

fn settings(
    db: &Connection,
    shared: &Mutex<Tracking>,
    action: &str,
    enabled: Option<bool>,
) -> Result<Value, String> {
    match action {
        "read" => (),
        "set" => {
            let enabled = enabled.ok_or("Missing preference")?;
            db.execute("UPDATE preferences SET enabled=?1 WHERE id=1", [enabled])
                .map_err(|e| e.to_string())?;
            let mut state = shared.lock();
            state.enabled = enabled;
            state.pending.clear();
        }
        "clear" => {
            db.execute("DELETE FROM daily", [])
                .map_err(|e| e.to_string())?;
        }
        _ => return Err("Invalid usage action".into()),
    }
    let mut stmt = db
        .prepare("SELECT day,source,uses,chars FROM daily ORDER BY day")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok(json!({
                "day": row.get::<_, String>(0)?,
                "source": row.get::<_, String>(1)?,
                "uses": row.get::<_, i64>(2)?,
                "chars": row.get::<_, i64>(3)?,
            }))
        })
        .and_then(|rows| rows.collect::<Result<Vec<_>, _>>())
        .map_err(|e| e.to_string())?;
    let state = shared.lock();
    Ok(json!({"enabled":state.enabled,"private":state.private,"rows":rows}))
}

#[tauri::command]
pub(super) async fn usage_stats(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    action: String,
    enabled: Option<bool>,
) -> Result<Value, String> {
    if window.label() != "main" {
        return Err("Settings window required".into());
    }
    let (tx, rx) = oneshot::channel();
    let store = app.state::<Store>();
    let usage = &store.usage;
    {
        // Serialize the reset with confirmation enqueueing, not with the later disk write.
        let mut tracking = usage.tracking.lock();
        if action == "clear" {
            tracking.pending.clear();
        }
        usage
            .worker
            .send(Event::Settings(action, enabled, tx))
            .map_err(|e| e.to_string())?;
    }
    rx.await.map_err(|e| e.to_string())?
}
