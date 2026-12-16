use super::Store;
use rusqlite::{params, Connection, Row};
use std::{collections::HashMap, path::Path};

struct Context {
    cwd: String,
    success: bool,
    previous: Option<String>,
    earlier: Option<String>,
}

impl Context {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            cwd: row.get::<_, Option<String>>(1)?.unwrap_or_default(),
            success: row.get::<_, i64>(2)? == 0,
            previous: row.get(3)?,
            earlier: row.get(4)?,
        })
    }

    fn weight(&self, other: &Self, project: &Path, age: f64, feedback: i64) -> f64 {
        let mut weight = 2f64.powf(-age.max(0.0) / (30.0 * 86400.0));
        if weight < 0.01 {
            return 0.0;
        }
        if !project.as_os_str().is_empty() && Path::new(&other.cwd).starts_with(project) {
            weight *= 4.0;
        }
        if self.success == other.success {
            weight *= 3.0;
        }
        if self.previous.is_some() && self.previous == other.previous {
            weight *= 4.0;
            if self.earlier.is_some() && self.earlier == other.earlier {
                weight *= 3.0;
            }
        }
        // Credit only the command actually executed, never an unexecuted suggestion.
        weight
            * match feedback {
                1 => 1.6,
                -1 => 1.15,
                _ => 1.0,
            }
    }
}

// Missing, invalid and expired predecessors terminate the context chain.
const PREDECESSORS: &str = "
 LEFT JOIN history p ON p.session_id=a.session_id AND p.execution_start=a.prediction_prev
    AND p.rowid<a.rowid AND p.prediction_prev IS NOT NULL AND p.exit_code<>127 AND p.start_time>=?3
 LEFT JOIN history q ON q.session_id=p.session_id AND q.execution_start=p.prediction_prev
    AND q.rowid<p.rowid AND q.prediction_prev IS NOT NULL AND q.exit_code<>127 AND q.start_time>=?3";

// Each edge belongs to its destination row. An absent, expired or deleted
// endpoint breaks the chain, even when SQLite reuses a rowid.
pub(in crate::app) fn suggest(
    state: &Store,
    id: &str,
    started: &str,
    cwd: Option<&str>,
) -> Option<String> {
    if state
        .dir
        .join("sessions")
        .join(uuid::Uuid::parse_str(id).ok()?.to_string())
        .join("history-active")
        .exists()
    {
        return None;
    }
    lookup(state, id, started, cwd)
}

pub(super) fn lookup(state: &Store, id: &str, started: &str, cwd: Option<&str>) -> Option<String> {
    if started.is_empty()
        || !state.enabled()
        || !state.sessions.lock().contains_key(id)
        || state
            .active
            .lock()
            .as_deref()
            .is_some_and(|active| active != id)
        || state.focused.lock().get(id) == Some(&false)
    {
        return None;
    }
    let session = uuid::Uuid::parse_str(id).ok()?.to_string();
    let dir = state.dir.join("sessions").join(session);
    if dir
        .join("snippet-active")
        .metadata()
        .is_ok_and(|m| m.len() > 0)
        || std::fs::read_to_string(dir.join("history-start")).ok()? != started
    {
        return None;
    }
    let policy = state.history.lock().clone();
    if !policy.predicts() {
        return None;
    }
    let db = Connection::open_with_flags(
        state.dir.join("history.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .ok()?;
    db.busy_timeout(std::time::Duration::from_millis(15)).ok()?;
    let cutoff = if policy.days() == 0 {
        0
    } else {
        chrono::Utc::now().timestamp() - policy.days() * 86400
    };
    let (source, mut context): (String, Context) = db
        .query_row(
            &format!(
        "SELECT a.command,a.cwd,a.exit_code,p.command,q.command FROM history a {PREDECESSORS}
         WHERE a.session_id=?1 AND a.execution_start=?2 AND a.prediction_prev IS NOT NULL
         AND a.exit_code<>127 AND a.start_time>=?3"),
            params![id, started, cutoff],
            |row| Ok((row.get(0)?, Context::read(row)?)),
        )
        .ok()?;
    if !policy.allowed(&source) {
        return None;
    }
    context.previous = context.previous.filter(|cmd| policy.allowed(cmd));
    context.earlier = context.earlier.filter(|cmd| policy.allowed(cmd));
    let project = super::project::root(Path::new(cwd.unwrap_or(&context.cwd)));
    // Bound the index walk even when most occurrences have no eligible successor.
    let mut query = db.prepare(&format!(
        "SELECT b.command,b.cwd,a.exit_code,p.command,q.command,unixepoch()-b.start_time,b.prediction_feedback
         FROM history a INDEXED BY prediction_source CROSS JOIN history b INDEXED BY prediction_next
         ON b.session_id=a.session_id AND b.prediction_prev=a.execution_start {PREDECESSORS}
         WHERE a.command=?1 AND a.prediction_prev IS NOT NULL AND b.prediction_prev IS NOT NULL
         AND a.rowid>=coalesce((SELECT rowid FROM history INDEXED BY prediction_source
             WHERE command=?1 AND prediction_prev IS NOT NULL ORDER BY rowid DESC LIMIT 1 OFFSET 159),0)
         AND a.rowid<b.rowid AND a.exit_code<>127 AND b.exit_code<>127
         AND a.start_time>=?3 AND b.start_time>=?3
         ORDER BY a.rowid DESC LIMIT ?2")).ok()?;
    let mut rows = query.query(params![source, 100, cutoff]).ok()?;
    let mut counts = HashMap::new();
    let mut total = 0.0;
    while let Some(row) = rows.next().ok()? {
        let command: String = row.get(0).ok()?;
        if !policy.allowed(&command) {
            continue;
        }
        let weight = context.weight(
            &Context::read(row).ok()?,
            project,
            row.get(5).ok()?,
            row.get::<_, Option<i64>>(6).ok()?.unwrap_or_default(),
        );
        if weight == 0.0 {
            continue;
        }
        total += weight;
        let entry = counts.entry(command).or_insert((0, 0.0));
        entry.0 += 1;
        entry.1 += weight;
    }
    let (command, (count, score)) = counts
        .into_iter()
        .max_by(|a, b| a.1 .1.total_cmp(&b.1 .1))?;
    if count < 3 || score < total * 0.7 || command == source || command.chars().count() > 160 {
        return None;
    }
    let current = state.history.lock();
    (current.revision == policy.revision && current.predicts()).then_some(command)
}
