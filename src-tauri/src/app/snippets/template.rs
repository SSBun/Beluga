use super::super::smart::project;
use regex::Regex;
use std::{collections::BTreeMap, path::Path, sync::LazyLock};

static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\$\{(?:(\d+)(?::([^{}]*))?|(cwd|project|git\.branch|date|time))\}").unwrap()
});

fn branch(root: &Path) -> Option<String> {
    let git = root.join(".git");
    let dir = if git.is_file() {
        let spec = project::text(&git)?;
        root.join(spec.trim().strip_prefix("gitdir: ")?)
    } else {
        git
    };
    let head = project::text(&dir.join("HEAD"))?;
    let line = head.trim();
    if let Some(name) = line.strip_prefix("ref: refs/heads/") {
        Some(name.into())
    } else if line.len() >= 7 && line.bytes().all(|b| b.is_ascii_hexdigit()) {
        Some(line[..7].into())
    } else {
        None
    }
}

// Escape only resolved data. Literal shell syntax belongs to the user's template.
fn quote_value(prefix: &str, value: &str) -> Result<String, String> {
    if value.chars().any(char::is_control) {
        return Err("Invalid control character in snippet variable".into());
    }
    let mut quote = None;
    let mut escaped = false;
    for ch in prefix.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && quote != Some('\'') {
            escaped = true;
            continue;
        }
        if quote == Some(ch) {
            quote = None
        } else if quote.is_none() && matches!(ch, '\'' | '"') {
            quote = Some(ch)
        }
    }
    Ok(match quote {
        Some('\'') => value.replace('\'', "'\\''"),
        Some('"') => value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('$', "\\$")
            .replace('`', "\\`")
            .replace('!', "\\!"),
        _ if value
            .chars()
            .all(|c| c.is_alphanumeric() || "_./-:@+".contains(c)) =>
        {
            value.into()
        }
        _ => format!("'{}'", value.replace('\'', "'\\''")),
    })
}

// ZLE counts characters, not UTF-8 bytes. Each stop stores its position in the
// original text so edits to an earlier field can shift all subsequent offsets.
pub(super) fn expand(template: &str, cwd: Option<&Path>) -> Result<String, String> {
    let now = chrono::Local::now();
    let mut text = String::new();
    let mut stops = BTreeMap::new();
    let mut end = None;
    let mut last = 0;
    for token in TOKEN.captures_iter(template) {
        let matched = token.get(0).unwrap();
        text.push_str(&template[last..matched.start()]);
        last = matched.end();
        if let Some(number) = token.get(1) {
            let index = number
                .as_str()
                .parse::<u16>()
                .map_err(|_| "Invalid snippet field number")?;
            if number.as_str() != index.to_string() {
                return Err("Use field numbers without leading zeroes".into());
            }
            let start = text.chars().count();
            let default = token.get(2).map_or("", |m| m.as_str());
            if index == 0 {
                if matched.as_str() != "${0}" || end.replace((start, last)).is_some() {
                    return Err("Use ${0} only once, without a default".into());
                }
            } else {
                if stops
                    .insert(index, (start, default.chars().count(), last))
                    .is_some()
                {
                    return Err("Each snippet field needs a unique number".into());
                }
                text.push_str(default);
            }
        } else if let Some(dir) = cwd {
            let value = match &token[3] {
                "cwd" => dir.to_string_lossy().into_owned(),
                "project" => project::root(dir)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
                "git.branch" => {
                    branch(project::root(dir)).ok_or("No Git branch in this directory")?
                }
                "date" => now.format("%Y-%m-%d").to_string(),
                "time" => now.format("%H:%M:%S").to_string(),
                _ => unreachable!(),
            };
            text.push_str(&quote_value(&text, &value)?);
        }
        if text.len() > 16384 {
            return Err("Expanded command is too long".into());
        }
    }
    text.push_str(&template[last..]);
    let (final_pos, final_order) = end.unwrap_or((text.chars().count(), template.len() + 1));
    let fields = stops
        .values()
        .map(|(pos, len, order)| format!("{pos} {len} {order}"))
        .collect::<Vec<_>>()
        .join("\n");
    Ok(format!("{text}\n{final_pos} {final_order}\n{fields}\n"))
}
