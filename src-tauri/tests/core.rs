use beluga::geometry::{place_panel, Rect};
use beluga::terminal_model::TerminalModel;

#[test]
fn generator_timeout_uses_legacy_secs_and_nanos() {
    let timeout = beluga::app::generator_timeout(
        &serde_json::json!({"timeout":{"secs":"2","nanos":500_000_000}}),
    );
    assert_eq!(timeout, std::time::Duration::from_millis(2500));
}

#[tokio::test]
async fn generator_executes_with_explicit_environment_and_times_out() {
    let helper = std::path::Path::new(env!("CARGO_BIN_EXE_beluga-term"));
    let owner = beluga::process_guard::GeneratorOwner::default();
    let output = beluga::app::run_process(&serde_json::json!({"executable":"/usr/bin/printenv","arguments":["BELUGA_TEST_VALUE"],"env":[{"key":"BELUGA_TEST_VALUE","value":"fixture"}]}), helper, &owner).await.unwrap();
    assert_eq!(output["stdout"], "fixture\n");
    let start = std::time::Instant::now();
    let error = beluga::app::run_process(&serde_json::json!({"executable":"/bin/sh","arguments":["-c","sleep 20"],"timeout":{"secs":"0","nanos":100_000_000}}), helper, &owner).await.unwrap_err();
    assert!(error.contains("timed out"));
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
fn zsh_history_suggestion_is_not_input_until_accepted() {
    let mut model = TerminalModel::new("one", 80, 24);
    model.feed(b"\x1b]697;Shell=zsh\x07\x1b]697;ZshAutosuggestionColor=fg=8\x07\x1b]697;NewCmd=one\x07");
    model.feed(b"cd \x1b[38;5;8msrc/\x1b[0m\x1b[4D");
    let prompt = model.snapshot().unwrap();
    assert_eq!((prompt.buffer.as_str(), prompt.cursor), ("cd ", 3));

    // Accepting the suggestion can move the cursor before ZLE repaints it.
    model.feed(b"\x1b[4C");
    assert_eq!(model.snapshot().unwrap().buffer, "cd src/");
    model.feed(b"\x1b[4Dsrc/\x1b[2D");
    let edited = model.snapshot().unwrap();
    assert_eq!((edited.buffer.as_str(), edited.cursor), ("cd src/", 5));
}

#[test]
fn new_prompt_does_not_reuse_prior_command() {
    let mut model = TerminalModel::new("one", 80, 24);
    model.feed(
        b"\x1b]697;NewCmd=one\x07echo hi\r\n\x1b]697;PreExec\x07\r\n\x1b]697;NewCmd=one\x07git ",
    );
    assert_eq!(model.snapshot().unwrap().buffer, "git ");
}
