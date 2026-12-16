use super::Store;
use chrono::Local;
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::{path::Path, time::Duration};
use tauri::{Emitter, Manager};

// Character positions refer to the original command, including non-ASCII text.
pub(super) fn matches(command: &str, query: &str) -> Option<Vec<usize>> {
    let mut chars = command.chars().enumerate();
    query
        .chars()
        .map(|needle| {
            chars
                .find(|(_, c)| c.to_lowercase().eq(needle.to_lowercase()))
                .map(|(i, _)| i)
        })
        .collect()
}

// Empty searches stay chronological. For a query, prefer compact matches near
// the beginning, then use prior acceptances, favorites and directory context.
fn relevance(hits: &[usize], uses: i64, favorite: bool, local: bool) -> i64 {
    let Some(&start) = hits.first() else { return 0 };
    let gaps = hits.last().unwrap() + 1 - start - hits.len();
    48 * i64::from(start == 0) + 32 * i64::from(gaps == 0) - (start.min(24) + gaps.min(32)) as i64
        + uses.clamp(0, 12) * 2
        + 12 * i64::from(favorite)
        + 8 * i64::from(local)
}

pub(in crate::app) fn request(
    app: &tauri::AppHandle,
    req: &Value,
) -> Result<Value, Box<dyn std::error::Error>> {
    let state = app.state::<Store>();
    let id = req["sessionId"].as_str().ok_or("Missing session")?;
    let session = uuid::Uuid::parse_str(id)?.to_string();
    let marker = state
        .dir
        .join("sessions")
        .join(&session)
        .join("history-active");
    let cwd = state
        .sessions
        .lock()
        .get(&session)
        .and_then(|s| {
            s.context["currentWorkingDirectory"]
                .as_str()
                .map(str::to_owned)
        })
        .ok_or("Inactive session")?;
    if std::fs::read_to_string(marker)? != req["nonce"].as_str().ok_or("Missing nonce")? {
        return Err("Inactive session".into());
    }
    let policy = state.history.lock().clone();
    if req["action"] == "check" {
        return Ok(json!({"revision":policy.revision}));
    }
    if req["palette"] == true {
        return super::palette::request(&state, &session, Path::new(&cwd), req, &policy);
    }
    if !policy.readable() {
        return Ok(json!({"error":"disabled","revision":policy.revision}));
    }
    let action = req["action"].as_str().ok_or("Missing action")?;
    if action != "search"
        && (state.focused.lock().get(&session) == Some(&false)
            || req["revision"].as_u64() != Some(policy.revision))
    {
        return Err("Inactive or stale selection".into());
    }
    let mut db = Connection::open(state.dir.join("history.sqlite"))?;
    db.busy_timeout(Duration::from_millis(150))?;
    let query = req["query"].as_str().unwrap_or_default();
    if query.len() > 512 {
        return Err("Query too long".into());
    }
    let mut results = Vec::new();
    let target = match action {
        "search" => None,
        "delete" | "select" | "favorite" | "snippet" => {
            Some(req["item"]["id"].as_i64().ok_or("Missing row")?)
        }
        _ => return Err("Unknown action".into()),
    };
    // Continue below the previous (score, rowid) pair even when other sessions
    // append newer rows. Keep at most one page in memory on the broker.
    let before = req["before"]["score"]
        .as_i64()
        .zip(req["before"]["id"].as_i64());
    const PAGE: usize = 24;
    let current_dir = Path::new(&cwd);
    let scope = req["scope"].as_u64().unwrap_or(0);
    let root = (scope == 1).then(|| super::project::root(current_dir));
    let today = Local::now().date_naive();
    let days = req["days"].as_i64().unwrap_or(0);
    let status = req["status"].as_u64().unwrap_or(0);
    let favorites = req["favorites"] == true;
    let mut ranked = std::collections::BTreeMap::new();
    let mut statement = db.prepare(
        "SELECT h.rowid, rtrim(h.command), h.cwd, h.start_time, h.exit_code,
            h.favorite, h.duration_ms, coalesce(c.uses,0)
        FROM history h LEFT JOIN history_choices c ON c.command=rtrim(h.command)
        WHERE h.rowid BETWEEN ?1 AND ?2
        AND (?3=0 OR h.start_time >= unixepoch()-?3*86400) AND h.exit_code IS NOT 127
        AND (?4=0 OR h.favorite=1)
        AND (?5=0 OR (?5=1 AND h.exit_code=0) OR (?5=2 AND h.exit_code<>0) OR (?5=3 AND h.exit_code IS NULL))
        ORDER BY h.rowid DESC",
    )?;
    let mut rows = statement.query(params![
        target.unwrap_or(0),
        target.unwrap_or_else(|| if query.is_empty() {
            before.map_or(i64::MAX, |(_, id)| id.saturating_sub(1))
        } else {
            i64::MAX
        }),
        policy.days(),
        favorites,
        status
    ])?;
    while let Some(row) = rows.next()? {
        let dir = row.get::<_, Option<String>>(2)?.unwrap_or_default();
        let path = Path::new(&dir);
        if (scope == 2 && path != current_dir) || root.is_some_and(|r| !path.starts_with(r)) {
            continue;
        }
        let time = row.get::<_, Option<i64>>(3)?;
        if days > 0 {
            let Some(date) = time.and_then(|t| chrono::DateTime::from_timestamp(t, 0)) else {
                continue;
            };
            if !(0..days).contains(&(today - date.with_timezone(&Local).date_naive()).num_days()) {
                continue;
            }
        }
        let command: String = row.get(1)?;
        let Some(hits) = matches(&command, query) else {
            continue;
        };
        if !policy.allowed(&command) {
            continue;
        }
        let id: i64 = row.get(0)?;
        let favorite: bool = row.get(5)?;
        let score = relevance(&hits, row.get(7)?, favorite, path == current_dir);
        let key = (score, id);
        if before.is_some_and(|cursor| key >= cursor) {
            continue;
        }
        if ranked.len() == PAGE && ranked.first_key_value().is_some_and(|(k, _)| *k >= key) {
            continue;
        }
        ranked.insert(key,json!({
            "id":id,"score":score,"command":command,"hits":hits,"cwd":dir.chars().take(1024).collect::<String>(),"time":time,
            "code":row.get::<_,Option<i64>>(4)?,"favorite":favorite,"durationMs":row.get::<_,Option<i64>>(6)?
        }));
        if ranked.len() > PAGE {
            ranked.pop_first();
        }
        if query.is_empty() && ranked.len() == PAGE {
            break;
        }
    }
    results.extend(ranked.into_values().rev());
    drop(rows);
    drop(statement);
    let mut current = state.history.lock();
    if !current.readable() || current.revision != policy.revision {
        return Err("Policy changed".into());
    }
    if let Some(rowid) = target {
        if results.first() != Some(&req["item"]) {
            return Err("Stale record".into());
        }
        if action == "snippet" {
            let command = results[0]["command"].as_str().ok_or("Missing command")?;
            app.emit_to("main", "history-snippet-draft", command)?;
            crate::status_menu::show_main(app);
            return Ok(json!({"opened":true}));
        }
        if action == "favorite" {
            let changed = db.execute("UPDATE history SET favorite=1-favorite WHERE rowid=?1 AND favorite=?2 AND rtrim(command)=?3 AND start_time IS ?4",
                params![rowid,results[0]["favorite"].as_bool(),results[0]["command"].as_str(),results[0]["time"].as_i64()])?;
            if changed != 1 {
                return Err("Stale favorite".into());
            }
            current.revision = current.revision.wrapping_add(1);
            return Ok(json!({"updated":true}));
        }
        if action == "delete" {
            let command = results[0]["command"].as_str().ok_or("Missing command")?;
            let tx = db.transaction()?;
            if tx.execute(
                "DELETE FROM history WHERE rowid=?1 AND rtrim(command)=?2 AND start_time IS ?3",
                params![rowid, command, results[0]["time"].as_i64()],
            )? != 1
            {
                return Err("Record changed".into());
            }
            tx.execute("DELETE FROM history_choices WHERE command=?1 AND NOT EXISTS (SELECT 1 FROM history WHERE rtrim(command)=?1)",[command])?;
            tx.commit()?;
            current.revision = current.revision.wrapping_add(1);
            drop(current);
            let _ = app.emit("history-changed", ());
            return Ok(json!({"deleted":true}));
        }
    }
    Ok(json!({"items":results,"revision":policy.revision}))
}
