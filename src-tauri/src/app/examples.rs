use flate2::read::ZlibDecoder;
use std::{collections::HashMap, io::Read, process::Stdio, sync::LazyLock};
use tauri::Manager;
use tokio::io::AsyncWriteExt;

const DATA: &[u8] = include_bytes!("../../examples-data/pages.bin");
static INDEX: LazyLock<HashMap<&'static str, (usize, usize)>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../examples-data/index.json"))
        .expect("Invalid TLDR index")
});

type Row = (String, String, Vec<String>);
fn read(page: &str) -> Option<Vec<Row>> {
    let &(start, length) = INDEX.get(page)?;
    let bytes = DATA.get(start..start.checked_add(length)?)?;
    serde_json::from_reader(ZlibDecoder::new(bytes).take(65536)).ok()
}

fn enabled(window: &tauri::WebviewWindow) -> bool {
    window.label() == "autocomplete"
        && window.state::<super::Store>().settings.lock()["autocomplete.documentation"] != false
}

#[tauri::command]
pub(super) async fn command_examples(window: tauri::WebviewWindow, page: String) -> Vec<Row> {
    if !enabled(&window) {
        return vec![];
    }
    read(&page).unwrap_or_default()
}

// The webview supplies an identifier only. Never send terminal input or a newline.
#[tauri::command]
pub(super) async fn copy_example(
    window: tauri::WebviewWindow,
    page: String,
    index: usize,
) -> Result<(), ()> {
    if !enabled(&window) {
        return Err(());
    }
    let rows = read(&page).ok_or(())?;
    let (_, text, _) = rows.get(index).ok_or(())?;
    if text.chars().any(char::is_control) {
        return Err(());
    }
    let mut child = tokio::process::Command::new("/usr/bin/pbcopy")
        .env("LC_ALL", "en_US.UTF-8")
        .stdin(Stdio::piped())
        .kill_on_drop(true)
        .spawn()
        .map_err(|_| ())?;
    child
        .stdin
        .take()
        .ok_or(())?
        .write_all(text.as_bytes())
        .await
        .map_err(|_| ())?;
    let status = tokio::time::timeout(std::time::Duration::from_secs(2), child.wait())
        .await
        .map_err(|_| ())?
        .map_err(|_| ())?;
    if status.success() {
        Ok(())
    } else {
        Err(())
    }
}
