use beluga::input_safety::{connect_bounded, read_message, BoundedSocket, IO_BUDGET};
use beluga::integrations::application_data_dir;
use chrono::{Local, TimeZone};
use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    terminal,
};
use serde_json::{json, Value};
use std::{
    fs,
    io::{self, BufReader, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};
use unicode_width::UnicodeWidthChar;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub fn shortcuts(dir: &Path) -> beluga::shortcuts::Shortcuts {
    let options = fs::read(dir.join("history-options.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .unwrap_or_default();
    beluga::shortcuts::Shortcuts::from_options(&options)
}

struct Screen(PathBuf);
impl Drop for Screen {
    fn drop(&mut self) {
        let _ = write!(io::stderr(), "\x1b[0m\x1b[?2004l\x1b[?25h\x1b[?1049l");
        let _ = terminal::disable_raw_mode();
        let _ = fs::remove_file(&self.0);
    }
}

const SOURCES: [&str; 7] = [
    "historyPickerAll",
    "historyPickerPrediction",
    "historyPickerStars",
    "historyPickerScripts",
    "historyPickerSnippets",
    "historyPickerCLI",
    "historyPickerTitle",
];

struct Picker {
    palette: bool,
    dir: PathBuf,
    session: String,
    nonce: String,
    query: String,
    items: Vec<Value>,
    index: usize,
    confirm: bool,
    message: &'static str,
    labels: Value,
    language: Value,
    revision: Value,
    scope: usize,
    date: usize,
    status: usize,
    favorites: bool,
}
impl Picker {
    fn text(&self, key: &str) -> &str {
        self.labels[key].as_str().unwrap_or("—")
    }
    fn request(&mut self, action: &str, more: bool) -> Result<Value> {
        let stream = connect_bounded(&self.dir.join("broker.sock"), IO_BUDGET)?;
        stream.set_read_timeout(Some(Duration::from_secs(2)))?;
        let writer = BoundedSocket::new(stream.try_clone()?);
        writer.send(&json!({
            "kind":"historySearch", "sessionId":self.session, "nonce":self.nonce,
            "palette":self.palette, "offset":if more { self.items.len() } else { 0 },
            "revision": self.revision,
            "query":self.query, "action":action, "language":self.language,
            "before":if more { self.items.last().map(|v|json!({"score":v["score"],"id":v["id"]})) } else {None},
            "scope":self.scope, "days":([0,1,7,30][self.date]), "status":self.status, "favorites":self.favorites,
            "item":if matches!(action, "select" | "delete" | "favorite" | "snippet") {self.items.get(self.index)} else {None}
        }))?;
        let reply = read_message(&mut BufReader::new(stream))?.ok_or("History unavailable")?;
        if reply["labels"].is_object() {
            self.labels = reply["labels"].clone();
            self.language = reply["language"].clone();
        }
        Ok(reply)
    }
    fn load(&mut self, more: bool) -> Result<()> {
        let reply = self.request("search", more)?;
        if more && reply["revision"] != self.revision {
            return self.load(false);
        }
        self.revision = reply["revision"].clone();
        if !more || reply["error"].is_string() {
            self.items.clear();
            self.index = 0;
        }
        if let Some(items) = reply["items"].as_array() {
            self.items.extend_from_slice(items);
        }
        self.message = match reply["error"].as_str() {
            Some("disabled") => "historyPickerDisabled",
            Some(_) => "historyPickerError",
            None if self.items.is_empty() => "historyPickerEmpty",
            None if self.palette => "historyPickerPaletteHelp",
            _ => "historyPickerHelp",
        };
        Ok(())
    }
    fn draw(&self) -> Result<()> {
        let (width, height) = terminal::size()?;
        let width = usize::from(width.saturating_sub(1));
        let count = usize::from(height.saturating_sub(6)) / 2;
        let start = self.index.saturating_sub(count.saturating_sub(1));
        let mut frame = String::from("\x1b[H\x1b[2J\x1b[1;36m");
        frame += &clip(
            &format!(
                "BELUGA   /   {}",
                self.text(if self.palette {
                    "historyPickerPalette"
                } else {
                    "historyPickerTitle"
                })
            ),
            width,
            &[],
        );
        frame += "\x1b[0m\r\n› ";
        frame += &clip(&self.query, width.saturating_sub(3), &[]);
        frame += "\x1b[36m▏\x1b[0m\r\n";
        let filters = if self.palette {
            format!("F2  {}", self.text(SOURCES[self.scope]))
        } else {
            format!(
                "F2 {}   F3 {}   F4 {}   F5 {} {}",
                self.text(
                    [
                        "historyPickerScope",
                        "historyPickerProject",
                        "historyPickerDir"
                    ][self.scope]
                ),
                self.text(
                    [
                        "historyPickerDate",
                        "historyPickerToday",
                        "historyPickerWeek",
                        "historyPickerMonth"
                    ][self.date]
                ),
                self.text(
                    [
                        "historyPickerStatus",
                        "historyPickerOk",
                        "historyPickerFail",
                        "historyPickerUnknown"
                    ][self.status]
                ),
                if self.favorites { "★" } else { "☆" },
                self.text("historyPickerStars")
            )
        };
        frame += &clip(&filters, width, &[]);
        frame += "\r\n";
        for (i, item) in self.items.iter().enumerate().skip(start).take(count) {
            let hits: Vec<usize> = serde_json::from_value(item["hits"].clone())?;
            if i == self.index {
                frame += "\x1b[7m";
            }
            frame += if item["favorite"] == true {
                " ★ "
            } else if i == self.index {
                " › "
            } else {
                "   "
            };
            frame += &clip(
                item["command"].as_str().unwrap_or_default(),
                width.saturating_sub(3),
                &hits,
            );
            frame += "\x1b[0m\r\n\x1b[2m";
            if self.palette {
                let source = item["source"].as_u64().unwrap_or_default() as usize;
                let label = self.text(SOURCES.get(source).copied().unwrap_or(SOURCES[0]));
                frame += &clip(
                    &format!(
                        "   {}   {}",
                        label,
                        item["detail"].as_str().unwrap_or_default()
                    ),
                    width,
                    &[],
                );
                frame += "\x1b[0m\r\n";
                continue;
            }
            let date = item["time"]
                .as_i64()
                .and_then(|v| Local.timestamp_opt(v, 0).single())
                .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
                .unwrap_or_else(|| "—".into());
            let code = item["code"]
                .as_i64()
                .map(|v| v.to_string())
                .unwrap_or_else(|| "—".into());
            let duration = match item["durationMs"].as_u64() {
                Some(ms) if ms < 1000 => format!("{ms} ms"),
                Some(ms) => format!("{:.2} s", ms as f64 / 1000.),
                None => "—".into(),
            };
            frame += &clip(
                &format!(
                    "   {date}   {}   {duration}   {}",
                    self.text("historyPickerExit").replace("{code}", &code),
                    item["cwd"].as_str().unwrap_or_default()
                ),
                width,
                &[],
            );
            frame += "\x1b[0m\r\n";
        }
        frame += &format!(
            "\x1b[{};1H{}",
            height.saturating_sub(1).max(1),
            clip(
                self.text(if self.palette {
                    "historyPickerPaletteActions"
                } else {
                    "historyPickerActions"
                }),
                width,
                &[]
            )
        );
        let help = self.text(if self.confirm {
            "historyPickerConfirm"
        } else {
            self.message
        });
        frame += &format!(
            "\x1b[{};1H\x1b[36m{}\x1b[0m",
            height.max(1),
            clip(help, width, &[])
        );
        io::stderr().write_all(frame.as_bytes())?;
        Ok(())
    }
    fn interact(&mut self) -> Result<Option<String>> {
        let mut pending = None;
        self.load(false)?;
        loop {
            self.draw()?;
            while pending.is_none() && !event::poll(Duration::from_millis(750))? {
                let reply = self.request("check", false)?;
                if reply["revision"] != self.revision {
                    self.confirm = false;
                    self.load(false)?;
                    self.draw()?;
                } else if reply["labels"].is_object() {
                    self.draw()?;
                }
            }
            let event = match pending.take() {
                Some(event) => event,
                None => event::read()?,
            };
            if let Event::Paste(text) = event {
                if !self.confirm && self.query.len() + text.len() <= 512 {
                    self.query.extend(text.chars().filter(|c| !c.is_control()));
                    self.load(false)?;
                }
                continue;
            }
            let Event::Key(key) = event else { continue };
            let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
            if ctrl && key.code == KeyCode::Char('c') {
                return Ok(None);
            }
            if self.confirm {
                self.confirm = false;
                if !ctrl && matches!(key.code, KeyCode::Char('y' | 'Y')) {
                    let deleted = self.request("delete", false)?["deleted"] == true;
                    self.load(false)?;
                    if !deleted {
                        self.message = "historyPickerError";
                    }
                }
                continue;
            }
            match key.code {
                KeyCode::Esc => return Ok(None),
                KeyCode::Up => self.index = self.index.saturating_sub(1),
                KeyCode::Down => {
                    if self.index + 1 == self.items.len() {
                        self.load(true)?;
                    }
                    if self.index + 1 < self.items.len() {
                        self.index += 1;
                    }
                }
                KeyCode::F(2) if self.palette => {
                    self.scope = (self.scope + 1) % SOURCES.len();
                    self.load(false)?;
                }
                KeyCode::F(n @ 2..=5) if !self.palette => {
                    match n {
                        2 => self.scope = (self.scope + 1) % 3,
                        3 => self.date = (self.date + 1) % 4,
                        4 => self.status = (self.status + 1) % 4,
                        _ => self.favorites = !self.favorites,
                    }
                    self.load(false)?;
                }
                KeyCode::Char('f') if !self.palette && ctrl && !self.items.is_empty() => {
                    let id = self.items[self.index]["id"].clone();
                    let changed = self.request("favorite", false)?["updated"] == true;
                    self.load(false)?;
                    if !changed {
                        self.message = "historyPickerError";
                    }
                    if let Some(i) = self.items.iter().position(|v| v["id"] == id) {
                        self.index = i;
                    }
                }
                KeyCode::Char('t') if !self.palette && ctrl && !self.items.is_empty() => {
                    if self.request("snippet", false)?["opened"] == true {
                        return Ok(None);
                    }
                    self.load(false)?;
                    self.message = "historyPickerError";
                }
                KeyCode::Char('d') if !self.palette && ctrl => {
                    self.confirm = !self.items.is_empty()
                }
                KeyCode::Enter | KeyCode::Char('y') if key.code == KeyCode::Enter || ctrl => {
                    if self.items.is_empty() {
                        continue;
                    }
                    let reply = self.request("select", false)?;
                    let Some(command) = reply["items"][0]["command"].as_str() else {
                        self.load(false)?;
                        continue;
                    };
                    if command.is_empty() || command.chars().any(char::is_control) {
                        return Ok(None);
                    }
                    if key.code == KeyCode::Enter {
                        if self.palette {
                            if let Some(payload) = reply["items"][0]["payload"].as_str() {
                                return Ok(Some(payload.to_owned()));
                            }
                        }
                        return Ok(Some(command.to_owned()));
                    }
                    let mut child = Command::new("/usr/bin/pbcopy")
                        .stdin(Stdio::piped())
                        .spawn()?;
                    child
                        .stdin
                        .take()
                        .ok_or("Clipboard unavailable")?
                        .write_all(command.as_bytes())?;
                    if child.wait()?.success() {
                        return Ok(None);
                    }
                    self.message = "historyPickerCopyError";
                }
                KeyCode::Backspace => {
                    self.query.pop();
                    self.load(false)?;
                }
                KeyCode::Char('u') if ctrl => {
                    self.query.clear();
                    self.load(false)?;
                }
                KeyCode::Char(c)
                    if !ctrl && !c.is_control() && self.query.len() + c.len_utf8() <= 512 =>
                {
                    self.query.push(c);
                    // Coalesce fast typing, preserving the first non-text event.
                    while self.query.len() < 509 && event::poll(Duration::from_millis(12))? {
                        let next = event::read()?;
                        if let Event::Key(key) = &next {
                            if let KeyCode::Char(ch) = key.code {
                                if !key.modifiers.contains(KeyModifiers::CONTROL)
                                    && !ch.is_control()
                                {
                                    self.query.push(ch);
                                    continue;
                                }
                            }
                        }
                        pending = Some(next);
                        break;
                    }
                    self.load(false)?;
                }
                _ => (),
            }
        }
    }
}

fn clip(text: &str, width: usize, hits: &[usize]) -> String {
    let mut out = String::new();
    let mut used = 0;
    for (i, c) in text.chars().enumerate() {
        if c.is_control() {
            continue;
        }
        used += c.width().unwrap_or(0);
        if used > width {
            break;
        }
        if hits.binary_search(&i).is_ok() {
            out.push_str("\x1b[1;33m");
            out.push(c);
            out.push_str("\x1b[22;39m");
        } else {
            out.push(c);
        }
    }
    out
}

pub fn run(palette: bool) -> Result<()> {
    let dir = application_data_dir(Path::new(&std::env::var_os("HOME").ok_or("Missing home")?));
    let session = uuid::Uuid::parse_str(&std::env::var("BELUGA_SESSION_ID")?)?.to_string();
    let marker = dir.join("sessions").join(&session).join("history-active");
    let nonce = uuid::Uuid::new_v4().to_string();
    terminal::enable_raw_mode()?;
    let screen = Screen(marker);
    fs::write(&screen.0, &nonce)?;
    write!(io::stderr(), "\x1b[?1049h\x1b[?25l\x1b[?2004h")?;
    let mut picker = Picker {
        palette,
        dir,
        session,
        nonce,
        query: String::new(),
        items: vec![],
        index: 0,
        confirm: false,
        message: "historyPickerHelp",
        language: Value::Null,
        labels: Value::Null,
        revision: Value::Null,
        scope: 0,
        date: 0,
        status: 0,
        favorites: false,
    };
    let choice = picker.interact()?;
    drop(screen);
    if let Some(command) = choice {
        print!("{command}");
    }
    Ok(())
}
