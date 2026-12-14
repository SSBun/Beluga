use parking_lot::Mutex;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::LazyLock,
    time::{Duration, Instant},
};

type Cache = HashMap<(PathBuf, String), (Instant, Vec<Value>)>;
static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Default::default);

pub(in crate::app) fn root(cwd: &Path) -> &Path {
    cwd.ancestors()
        .find(|p| p.join(".git").exists() || p.join("pnpm-workspace.yaml").is_file())
        .or_else(|| {
            cwd.ancestors()
                .find(|p| p.join("package.json").is_file() || p.join("Cargo.toml").is_file())
        })
        .unwrap_or(cwd)
}
pub(in crate::app) fn text(file: &Path) -> Option<String> {
    let meta = fs::symlink_metadata(file).ok()?;
    if !meta.is_file() || meta.len() > 1_048_576 {
        return None;
    }
    let mut s = String::new();
    fs::File::open(file)
        .ok()?
        .take(1_048_576)
        .read_to_string(&mut s)
        .ok()?;
    Some(s)
}
fn package(file: &Path) -> Value {
    text(file)
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub(super) fn safe_token(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('-')
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || "-_.@/+:".contains(c))
}

pub(super) fn items(cwd: &Path, input: &str) -> Vec<Value> {
    let Some((before, _)) = input.rsplit_once(' ') else {
        return vec![];
    };
    let mode = match before.trim() {
        "npm run" | "yarn run" | "pnpm run" | "pnpm" | "yarn" => "scripts",
        "pnpm --filter" | "pnpm -F" => "workspace",
        "git switch" | "git checkout" | "git merge" | "git rebase" => "branch",
        "git push" | "git fetch" | "git pull" => "remote",
        "cargo run --bin" | "cargo build --bin" => "bin",
        "cargo build --features" | "cargo run --features" | "cargo check --features" => "features",
        "cargo build -p" | "cargo run -p" | "cargo check -p" | "cargo test -p" => "package",
        _ => return vec![],
    };
    let key = (cwd.to_path_buf(), mode.to_owned());
    if let Some((_, results)) = CACHE
        .lock()
        .get(&key)
        .filter(|(t, _)| t.elapsed() < Duration::from_secs(2))
    {
        return results.clone();
    }
    let mut results = vec![];
    let mut add = |name: &str, detail: &str| {
        if results.len() < 500 && safe_token(name) {
            let detail = if super::SECRET.is_match(detail) {
                "Project script"
            } else {
                detail
            };
            results.push(json!({"name":name,"description":detail.chars().take(160).collect::<String>(),"priority":78}));
        }
    };
    let base = root(cwd);
    for dir in cwd.ancestors() {
        if mode == "scripts" && dir.join("package.json").is_file() {
            let pkg = package(&dir.join("package.json"));
            if let Some(scripts) = pkg["scripts"].as_object() {
                for (k, v) in scripts {
                    add(k, v.as_str().unwrap_or("Project script"))
                }
            }
            break;
        }
        if mode == "branch" || mode == "remote" {
            let git = dir.join(".git");
            if git.is_dir() {
                if mode == "branch" {
                    let heads = git.join("refs/heads");
                    visit(&heads, 0, &mut 1000, &mut |p| {
                        if let Ok(rel) = p.strip_prefix(&heads) {
                            add(&rel.to_string_lossy(), "Git branch")
                        }
                    });
                    for line in text(&git.join("packed-refs")).unwrap_or_default().lines() {
                        if let Some((_, name)) = line.split_once(" refs/heads/") {
                            add(name, "Git branch")
                        }
                    }
                } else {
                    for line in text(&git.join("config")).unwrap_or_default().lines() {
                        if let Some(name) = line
                            .trim()
                            .strip_prefix("[remote \"")
                            .and_then(|s| s.strip_suffix("\"]"))
                        {
                            add(name, "Git remote")
                        }
                    }
                }
                break;
            }
        }
        let cargo_targets = matches!(mode, "bin" | "features") && dir.join("Cargo.toml").is_file();
        let mut target_dirs = vec![dir.to_path_buf()];
        if mode == "workspace" || mode == "package" || cargo_targets {
            let patterns = if mode == "workspace" {
                text(&dir.join("pnpm-workspace.yaml"))
                    .and_then(|s| serde_yaml::from_str::<Value>(&s).ok())
                    .unwrap_or_default()["packages"]
                    .take()
            } else {
                manifest(dir)["workspace"]["members"].take()
            };
            if let Some(patterns) = patterns.as_array() {
                let mut remaining = 1000;
                for pat in patterns.iter().filter_map(Value::as_str).take(64) {
                    if pat.starts_with('!')
                        || pat.contains("..")
                        || pat.contains("**")
                        || pat.starts_with('/')
                    {
                        continue;
                    }
                    let pattern =
                        format!("{}/{}", glob::Pattern::escape(&dir.to_string_lossy()), pat);
                    if let Ok(paths) = glob::glob(&pattern) {
                        for path in paths.flatten().take(remaining) {
                            remaining -= 1;
                            if !path.canonicalize().is_ok_and(|p| p.starts_with(dir)) {
                                continue;
                            }
                            if cargo_targets {
                                target_dirs.push(path);
                                continue;
                            }
                            let name = if mode == "workspace" {
                                package(&path.join("package.json"))["name"].take()
                            } else {
                                manifest(&path)["package"]["name"].take()
                            };
                            if let Some(name) = name.as_str() {
                                add(name, "Workspace package")
                            }
                        }
                    }
                }
                if !cargo_targets {
                    break;
                }
            }
        }
        if cargo_targets {
            for dir in &target_dirs {
                let cargo = manifest(dir);
                if mode == "features" {
                    if let Some(features) = cargo["features"].as_object() {
                        for k in features.keys() {
                            add(k, "Cargo feature")
                        }
                    }
                } else {
                    if let Some(bins) = cargo["bin"].as_array() {
                        for bin in bins {
                            if let Some(name) = bin["name"].as_str() {
                                add(name, "Cargo binary")
                            }
                        }
                    }
                    if cargo["package"]["autobins"] != false {
                        if dir.join("src/main.rs").is_file() {
                            if let Some(name) = cargo["package"]["name"].as_str() {
                                add(name, "Cargo binary")
                            }
                        }
                        for f in fs::read_dir(dir.join("src/bin"))
                            .into_iter()
                            .flatten()
                            .flatten()
                            .take(500)
                        {
                            let p = f.path();
                            if p.extension().is_some_and(|s| s == "rs")
                                || p.join("main.rs").is_file()
                            {
                                if let Some(n) = p.file_stem() {
                                    add(&n.to_string_lossy(), "Cargo binary")
                                }
                            }
                        }
                    }
                }
            }
            break;
        }
        if dir == base {
            break;
        }
    }
    let mut cache = CACHE.lock();
    if cache.len() >= 64 {
        cache.clear()
    }
    cache.insert(key, (Instant::now(), results.clone()));
    results
}
fn manifest(dir: &Path) -> Value {
    text(&dir.join("Cargo.toml"))
        .and_then(|s| toml::from_str(&s).ok())
        .unwrap_or_default()
}
fn visit(dir: &Path, depth: u8, remaining: &mut usize, add: &mut impl FnMut(&Path)) {
    if depth >= 12 || *remaining == 0 || !fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir()) {
        return;
    }
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        if *remaining == 0 {
            break;
        }
        *remaining -= 1;
        let path = entry.path();
        if entry.file_type().is_ok_and(|k| k.is_dir()) {
            visit(&path, depth + 1, remaining, add)
        } else {
            add(&path)
        }
    }
}
