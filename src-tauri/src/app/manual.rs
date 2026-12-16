use std::{collections::VecDeque, process::Stdio, time::Duration};
use tokio::{io::AsyncReadExt, process::Command, sync::Mutex};

// Serialize cold lookups and remember misses as well as successfully rendered pages.
static PAGES: Mutex<VecDeque<(String, String)>> = Mutex::const_new(VecDeque::new());
const LIMIT: u64 = 1024 * 1024;

fn valid_page(page: &str) -> bool {
    page.len() <= 96
        && page.starts_with(|c: char| c.is_ascii_alphanumeric())
        && page
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._+-".contains(&c))
}

async fn render(page: &str) -> Option<String> {
    // Read section 1 only. No shell, user MANPATH, pager or executable lookup.
    let file = [
        "/usr/share/man/man1",
        "/Library/Developer/CommandLineTools/usr/share/man/man1",
        "/Applications/Xcode.app/Contents/Developer/usr/share/man/man1",
        "/opt/homebrew/share/man/man1",
        "/usr/local/share/man/man1",
    ]
    .into_iter()
    .find_map(|root| {
        let path = format!("{root}/{page}.1");
        let meta = std::fs::metadata(&path).ok()?;
        if !meta.is_file() || meta.len() > LIMIT {
            return None;
        }
        std::fs::File::open(path).ok()
    })?;
    let mut child = Command::new("/usr/bin/mandoc")
        .args(["-Tascii", "-O", "width=1000"])
        .env_clear()
        .current_dir("/")
        .stdin(file)
        .stderr(Stdio::null())
        .stdout(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .ok()?;
    let mut bytes = Vec::new();
    child
        .stdout
        .take()?
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .await
        .ok()?;
    if bytes.len() as u64 > LIMIT || !child.wait().await.ok()?.success() {
        return None;
    }
    // mandoc represents bold and underline with overstrikes.
    let mut text = String::with_capacity(bytes.len());
    for byte in bytes {
        match byte {
            8 => {
                text.pop();
            }
            b'\n' | b'\t' | 32..=126 => text.push(byte as char),
            _ => (),
        }
    }
    Some(text)
}

fn excerpt(text: &str, option: Option<&str>) -> Option<String> {
    let mut lines = text.lines().peekable();
    let mut section = "";
    while let Some(line) = lines.next() {
        let header = line.trim();
        if header.is_empty() {
            continue;
        }
        if !line.starts_with(char::is_whitespace) {
            section = header;
            continue;
        }
        if !matches!(section, "DESCRIPTION" | "OPTIONS" | "COMMAND OPTIONS") {
            continue;
        }
        let mut body = header;
        if let Some(flag) = option {
            if !header.starts_with('-') {
                continue;
            }
            let (signature, inline) = header.split_once("  ").unwrap_or((header, ""));
            let found = signature
                .split(',')
                .any(|alias| alias.trim().split([' ', '=', '[', '\t']).next() == Some(flag));
            if !found {
                continue;
            }
            body = inline.trim();
            if body.is_empty() {
                let next = *lines.peek()?;
                if next.len() - next.trim_start().len() <= line.len() - line.trim_start().len() {
                    continue;
                }
                body = next.trim();
                lines.next();
            }
        } else if section != "DESCRIPTION" || header.starts_with('-') {
            continue;
        }
        if body.is_empty() {
            continue;
        }
        let mut result = body.to_owned();
        while result.len() < 600 {
            let Some(next) = lines.next() else { break };
            let next = next.trim();
            if next.is_empty() || next.starts_with('-') {
                break;
            }
            result.push(' ');
            result.push_str(next);
        }
        if result.len() > 600 {
            let end = result[..600].rfind(' ').unwrap_or(600);
            result.truncate(end);
            result.push('…');
        }
        return Some(result);
    }
    None
}

pub async fn lookup(page: String, option: Option<String>) -> Option<String> {
    if !valid_page(&page)
        || option
            .as_ref()
            .is_some_and(|s| !s.starts_with('-') || s.len() > 96)
    {
        return None;
    }
    let mut pages = PAGES.lock().await;
    if let Some((_, text)) = pages.iter().find(|(name, _)| name == &page) {
        return excerpt(text, option.as_deref());
    }
    let text = tokio::time::timeout(Duration::from_millis(800), render(&page))
        .await
        .ok()?
        .unwrap_or_default();
    let result = excerpt(&text, option.as_deref());
    if pages.len() >= 12 {
        pages.pop_front();
    }
    pages.push_back((page, text));
    result
}
