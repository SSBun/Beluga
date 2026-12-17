use serde_json::Value;
use std::{
    env,
    path::PathBuf,
    process::{Command, Stdio},
};

// A new Rex pane can already be focused before DECSET 1004 is enabled.
// Query off the PTY threads at startup or on a broker-requested recheck.
// This verifies the selected pane within this session, not the frontmost app.
pub(super) fn selected_pane() -> Option<bool> {
    let block = env::var("REX_BLOCK").ok()?;
    let bin = PathBuf::from(env::var_os("REX_BIN_DIR")?);
    if !block.starts_with("block:")
        || !bin.is_absolute()
        || !bin.ends_with("Rex Server.app/Contents/MacOS")
        || !env::var("REX_SERVER").ok()?.starts_with("unix://")
    {
        return None;
    }
    let output = Command::new(bin.join("rex"))
        .args([
            "--autostart=false",
            "--timeout",
            "500ms",
            "session",
            "inspect",
            &block,
            "--json",
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    focused(&serde_json::from_slice(&output.stdout).ok()?, &block)
}

fn focused(session: &Value, block: &str) -> Option<bool> {
    let active = session["active_window_id"].as_str()?;
    let window = session["windows"]
        .as_array()?
        .iter()
        .find(|window| window["window_id"].as_str() == Some(active))?;
    Some(window["focused_block_id"].as_str()? == block)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_the_selected_pane_in_the_active_tab_is_focused() {
        let session = json!({"active_window_id":"b", "windows":[
            {"window_id":"a", "focused_block_id":"old"},
            {"window_id":"b", "focused_block_id":"new"}
        ]});
        assert_eq!(focused(&session, "new"), Some(true));
        assert_eq!(focused(&session, "old"), Some(false));
        assert_eq!(focused(&session, "other"), Some(false));
        assert_eq!(focused(&json!({"windows":[]}), "new"), None);
    }
}
