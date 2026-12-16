use regex::Regex;
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, sync::LazyLock};

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Flag {
    name: Vec<String>,
    description: String,
    value: Option<String>,
    equals: bool,
}

static NAME: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^--?[a-zA-Z0-9][a-zA-Z0-9_-]*$").unwrap());
static ANSI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\x1b\[[0-9;?]*[ -/]*[@-~]").unwrap());
static COLUMN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r" {2,}|\t+").unwrap());
static VALUE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(?:<([^<>]+)>|([A-Z][A-Z0-9_-]*))$").unwrap());

impl Flag {
    pub(super) fn valid(&self) -> bool {
        !self.name.is_empty()
            && self.name.len() <= 8
            && self.name.iter().all(|s| s.len() <= 96 && NAME.is_match(s))
            && self.description.len() <= 2048
            && !self.description.chars().any(char::is_control)
            && self
                .value
                .as_ref()
                .is_none_or(|s| s.len() <= 80 && !s.chars().any(char::is_control))
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Command {
    pub name: String,
    pub(in crate::app) description: String,
    pub flags: Vec<Flag>,
    pub commands: Vec<Command>,
}

pub(super) const MAX_DEPTH: usize = 8;

fn command_token(name: &str) -> bool {
    name.len() <= 96
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_-.+:".contains(&c))
}

pub(super) fn valid_tree(flags: &[Flag], commands: &[Command], depth: usize) -> bool {
    depth <= MAX_DEPTH
        && flags.len() <= 256
        && flags.iter().all(Flag::valid)
        && commands.len() <= 256
        && commands.iter().all(|cmd| {
            command_token(&cmd.name)
                && cmd.description.len() <= 2048
                && !cmd.description.chars().any(char::is_control)
                && valid_tree(&cmd.flags, &cmd.commands, depth + 1)
        })
}

// Only parse rows inside a command list. Usage examples and argument markers
// such as [options] must never become command tokens.
fn commands(text: &str) -> Vec<Command> {
    let mut rows = Vec::new();
    let mut seen = HashSet::new();
    let mut section = false;
    let mut indent = None;
    for line in ANSI.replace_all(text, "").lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed.ends_with(':') && !line.starts_with(char::is_whitespace) {
            section = matches!(
                trimmed.to_ascii_lowercase().as_str(),
                "commands:" | "subcommands:" | "available commands:" | "available subcommands:"
            );
            indent = None;
            continue;
        }
        if !section || trimmed.len() > 2048 {
            continue;
        }
        let spaces = line.len() - line.trim_start().len();
        if spaces == 0 {
            section = false;
            continue;
        }
        if *indent.get_or_insert(spaces) != spaces {
            continue;
        }
        let mut columns = COLUMN.splitn(trimmed, 2);
        let signature = columns.next().unwrap_or_default();
        let mut words = signature.split_whitespace();
        let name = words
            .next()
            .unwrap_or_default()
            .split('|')
            .next()
            .unwrap_or_default();
        if !command_token(name)
            || words.any(|arg| !arg.starts_with(['[', '<']))
            || !seen.insert(name.to_owned())
        {
            continue;
        }
        let description = columns
            .next()
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        if description.chars().any(char::is_control) {
            continue;
        }
        rows.push(Command {
            name: name.to_owned(),
            description,
            flags: vec![],
            commands: vec![],
        });
        if rows.len() == 256 {
            break;
        }
    }
    rows
}

pub(super) fn refresh(
    text: &str,
    flags: &mut Vec<Flag>,
    children: &mut Vec<Command>,
    depth: usize,
) -> bool {
    let next = parse(text);
    let mut rows = if depth < MAX_DEPTH {
        commands(text)
    } else {
        vec![]
    };
    if next.is_empty() && rows.is_empty() {
        return false;
    }
    for row in &mut rows {
        if let Some(old) = children.iter_mut().find(|cmd| cmd.name == row.name) {
            row.flags = std::mem::take(&mut old.flags);
            row.commands = std::mem::take(&mut old.commands);
        }
    }
    *flags = next;
    *children = rows;
    true
}

fn parse(text: &str) -> Vec<Flag> {
    let mut seen = HashSet::new();
    let mut flags = Vec::new();
    for line in ANSI.replace_all(text, "").lines() {
        let line = line.trim();
        if !line.starts_with('-') || line.len() > 2048 {
            continue;
        }
        let mut columns = COLUMN.splitn(line, 2);
        let signature = columns.next().unwrap_or_default();
        let mut name = Vec::new();
        let mut value = None;
        let mut equals = false;
        let mut invalid = false;
        for part in signature.split([',', '|']) {
            let part = part.trim();
            let (flag, arg) = part.split_once([' ', '=']).unwrap_or((part, ""));
            if !NAME.is_match(flag) || seen.contains(flag) {
                invalid = true;
                break;
            }
            if !arg.is_empty() {
                let Some(caps) = VALUE.captures(arg.trim()) else {
                    invalid = true;
                    break;
                };
                value = caps
                    .get(1)
                    .or_else(|| caps.get(2))
                    .map(|m| m.as_str().to_owned());
                equals = part.contains('=');
            }
            name.push(flag.to_owned());
        }
        let description = columns
            .next()
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let flag = Flag {
            name,
            description,
            value,
            equals,
        };
        if invalid || !flag.valid() {
            continue;
        }
        seen.extend(flag.name.iter().cloned());
        flags.push(flag);
        if flags.len() >= 256 {
            break;
        }
    }
    flags
}
