use fig_verge::geometry::{place_panel, Rect};
use fig_verge::terminal_model::TerminalModel;

#[test]
fn generator_timeout_uses_legacy_secs_and_nanos() {
    let timeout = fig_verge::app::generator_timeout(
        &serde_json::json!({"timeout":{"secs":"2","nanos":500_000_000}}),
    );
    assert_eq!(timeout, std::time::Duration::from_millis(2500));
}

#[tokio::test]
async fn generator_executes_with_explicit_environment_and_times_out() {
    let output = fig_verge::app::run_process(&serde_json::json!({"executable":"/usr/bin/printenv","arguments":["FIG_VERGE_TEST_VALUE"],"env":[{"key":"FIG_VERGE_TEST_VALUE","value":"fixture"}]})).await.unwrap();
    assert_eq!(output["stdout"], "fixture\n");
    let start = std::time::Instant::now();
    let error = fig_verge::app::run_process(&serde_json::json!({"executable":"/bin/sh","arguments":["-c","sleep 20"],"timeout":{"secs":"0","nanos":100_000_000}})).await.unwrap_err();
    assert!(error.contains("超时"));
    assert!(start.elapsed() < std::time::Duration::from_secs(5));
}

#[test]
fn panel_flips_and_clamps_at_screen_edge() {
    let (frame, above, clipped) = place_panel(
        Rect {
            x: 990.,
            y: 760.,
            width: 8.,
            height: 18.,
        },
        Rect {
            x: 0.,
            y: 0.,
            width: 1000.,
            height: 800.,
        },
        320.,
        140.,
        0.,
        0.,
    );
    assert!(above && clipped);
    assert_eq!((frame.x, frame.y), (680., 620.));
}

#[test]
fn model_tracks_unicode_cursor_and_refuses_running_command() {
    let mut model = TerminalModel::new("test", 80, 24);
    model.feed(b"\x1b]697;NewCmd=test\x07");
    model.feed("git 中".as_bytes());
    let state = model.snapshot().unwrap();
    assert_eq!(state.buffer, "git 中");
    assert_eq!(state.cursor, 5);
    model.feed(b"\x1b]697;PreExec\x07");
    assert!(model.snapshot().is_none());
}

#[test]
fn new_prompt_does_not_reuse_prior_command() {
    let mut model = TerminalModel::new("one", 80, 24);
    model.feed(
        b"\x1b]697;NewCmd=one\x07echo hi\r\n\x1b]697;PreExec\x07\r\n\x1b]697;NewCmd=one\x07git ",
    );
    assert_eq!(model.snapshot().unwrap().buffer, "git ");
}
