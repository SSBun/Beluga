use fig_verge::app::{change_completion_setting, completion_enabled, disabled_intercepts};
use serde_json::json;

#[test]
fn switch_defaults_on_and_respects_persisted_off() {
    assert!(completion_enabled(&json!({})));
    assert!(!completion_enabled(&json!({"completion.enabled":false})));
    assert!(!completion_enabled(
        &json!({"completion.enabled":"invalid"})
    ));
    assert!(!completion_enabled(&json!([])));
}

#[test]
fn turning_off_releases_both_intercept_modes() {
    let result = disabled_intercepts(
        &json!({"interceptBoundKeystrokes":true,"interceptGlobalKeystrokes":true,"currentTerminalSessionId":"one"}),
    );
    assert_eq!(result["interceptBoundKeystrokes"], false);
    assert_eq!(result["interceptGlobalKeystrokes"], false);
    assert_eq!(result["currentTerminalSessionId"], "one");
}

#[test]
fn enabled_setting_is_persisted_and_failed_save_keeps_previous_state() {
    let dir = std::env::temp_dir().join(format!("fig-verge-control-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("settings.json");
    let mut settings = json!({"theme":"dark"});
    change_completion_setting(&mut settings, &path, false).unwrap();
    let saved: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert!(!completion_enabled(&saved));
    assert_eq!(saved["theme"], "dark");
    let before = settings.clone();
    assert!(
        change_completion_setting(&mut settings, &dir.join("missing/settings.json"), true).is_err()
    );
    assert_eq!(settings, before);
    std::fs::remove_dir_all(dir).unwrap();
}
