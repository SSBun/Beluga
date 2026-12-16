use beluga::process_guard::{run, GeneratorOwner};
use serde_json::json;
use std::{
    io::Write,
    os::fd::OwnedFd,
    os::unix::{net::UnixStream, process::CommandExt},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::Arc,
    time::{Duration, Instant},
};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("beluga-exit-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        self.0.stdin.take();
        let deadline = Instant::now() + Duration::from_millis(500);
        while Instant::now() < deadline {
            if !matches!(self.0.try_wait(), Ok(None)) {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn helper() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_beluga-term"))
}
async fn pid_file(path: &Path) -> i32 {
    let deadline = Instant::now() + Duration::from_secs(4);
    loop {
        if let Ok(text) = std::fs::read_to_string(path) {
            if let Ok(pid) = text.trim().parse() {
                return pid;
            }
        }
        assert!(Instant::now() < deadline, "Generator did not start");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}
async fn gone(pid: i32) {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        if unsafe { libc::kill(pid, 0) } < 0
            && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
        {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "Owned generator process {pid} survived"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}
fn job(fixture: &Fixture) -> serde_json::Value {
    let parent = beluga::integrations::shell_quote(&fixture.path("leader").to_string_lossy());
    let child = beluga::integrations::shell_quote(&fixture.path("descendant").to_string_lossy());
    json!({"executable":"/bin/sh","arguments":["-c",format!("echo $$ > {parent}; /bin/sleep 30 & echo $! > {child}; wait")]})
}

#[tokio::test]
async fn quitting_stops_generators_and_descendants_and_rejects_new_work() {
    let fixture = Fixture::new();
    let value = job(&fixture);
    let owner = Arc::new(GeneratorOwner::default());
    let copy = owner.clone();
    let task =
        tokio::spawn(async move { run(&value, helper(), &copy, Duration::from_secs(10)).await });
    let leader = pid_file(&fixture.path("leader")).await;
    let descendant = pid_file(&fixture.path("descendant")).await;
    owner.stop();
    let output = tokio::time::timeout(Duration::from_secs(3), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_ne!(output["exitCode"], 0);
    gone(leader).await;
    gone(descendant).await;
    assert!(run(
        &json!({"executable":"/usr/bin/true"}),
        helper(),
        &owner,
        Duration::from_secs(1)
    )
    .await
    .unwrap_err()
    .contains("shutting down"));
}

#[tokio::test]
async fn cancelling_a_request_closes_its_lifeline_and_stops_its_group() {
    let fixture = Fixture::new();
    let value = job(&fixture);
    let owner = Arc::new(GeneratorOwner::default());
    let copy = owner.clone();
    let task =
        tokio::spawn(async move { run(&value, helper(), &copy, Duration::from_secs(10)).await });
    let leader = pid_file(&fixture.path("leader")).await;
    let descendant = pid_file(&fixture.path("descendant")).await;
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    gone(leader).await;
    gone(descendant).await;
}

#[tokio::test]
async fn excessive_output_fails_closed_and_stops_the_generator() {
    let fixture = Fixture::new();
    let leader = beluga::integrations::shell_quote(&fixture.path("leader").to_string_lossy());
    let owner = GeneratorOwner::default();
    let error = run(&json!({"executable":"/bin/sh","arguments":["-c",format!("echo $$ > {leader}; exec /usr/bin/yes")]}), helper(), &owner, Duration::from_secs(4)).await.unwrap_err();
    assert!(error.contains("output limit"));
    gone(pid_file(&fixture.path("leader")).await).await;
}

#[tokio::test]
async fn generator_signal_is_reported_without_signalling_the_supervisor() {
    let owner = GeneratorOwner::default();
    let output = run(
        &json!({"executable":"/bin/sh","arguments":["-c","kill -TERM $$"]}),
        helper(),
        &owner,
        Duration::from_secs(4),
    )
    .await
    .unwrap();
    assert_eq!(output["exitCode"], 128 + libc::SIGTERM);
}

#[tokio::test]
async fn successful_generator_cannot_leave_background_children_running() {
    let owner = GeneratorOwner::default();
    let output = run(
        &json!({"executable":"/bin/sh","arguments":["-c","/bin/sleep 30 & printf '%s' $!"]}),
        helper(),
        &owner,
        Duration::from_secs(4),
    )
    .await
    .unwrap();
    assert_eq!(output["exitCode"], 0);
    gone(output["stdout"].as_str().unwrap().parse().unwrap()).await;
}

#[tokio::test]
async fn a_killed_application_owner_still_terminates_its_generator_group() {
    let fixture = Fixture::new();
    let (reader, mut writer) = UnixStream::pair().unwrap();
    let mut frame = serde_json::to_vec(&job(&fixture)).unwrap();
    frame.push(b'\n');
    writer.write_all(&frame).unwrap();
    // Only this throwaway process owns the lifeline's writing endpoint.
    let mut guard = Process(
        Command::new(helper())
            .arg("--process-guard")
            .process_group(0)
            .stdin(Stdio::from(OwnedFd::from(reader)))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let mut owner = Process(
        Command::new("/bin/sleep")
            .arg("30")
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::from(OwnedFd::from(writer)))
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let leader = pid_file(&fixture.path("leader")).await;
    let descendant = pid_file(&fixture.path("descendant")).await;
    owner.0.kill().unwrap();
    owner.0.wait().unwrap();
    gone(leader).await;
    gone(descendant).await;
    let deadline = Instant::now() + Duration::from_secs(2);
    while guard.0.try_wait().unwrap().is_none() {
        assert!(
            Instant::now() < deadline,
            "Generator supervisor did not exit"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

#[test]
fn a_disconnected_owner_cannot_launch_a_queued_generator() {
    let fixture = Fixture::new();
    let (reader, mut writer) = UnixStream::pair().unwrap();
    let mut frame = serde_json::to_vec(&job(&fixture)).unwrap();
    frame.push(b'\n');
    writer.write_all(&frame).unwrap();
    drop(writer);
    let output = Command::new(helper())
        .arg("--process-guard")
        .stdin(Stdio::from(OwnedFd::from(reader)))
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(!fixture.path("leader").exists());
    assert!(!fixture.path("descendant").exists());
}

#[test]
fn offline_shell_keeps_reconnect_hooks_and_user_zdotdir() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = Fixture::new();
    let helper = fixture.path("offline-helper");
    std::fs::write(&helper, "#!/bin/sh\nexit 1\n").unwrap();
    std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::write(fixture.path(".zshrc"), "").unwrap();
    let script = fixture.path("integration.zsh");
    std::fs::write(&script, include_str!("../shell/integration.zsh")).unwrap();
    let command = format!(
        r#"source {}
        function user_hook() {{ :; }}
        add-zsh-hook precmd user_hook
        _beluga_precmd
        (( ${{precmd_functions[(Ie)_beluga_precmd]}} > 0 )) || exit 2
        (( ${{preexec_functions[(Ie)_beluga_preexec]}} > 0 )) || exit 3
        (( ${{precmd_functions[(Ie)user_hook]}} > 0 )) || exit 4
        [[ $BELUGA_USER_ZDOTDIR == $EXPECTED_ZDOTDIR && $BELUGA_ACTIVE == 1 ]] || exit 5
        [[ $ZDOTDIR == $BELUGA_INTEGRATION_ZDOTDIR ]] || exit 6
        _beluga_line_init"#,
        beluga::integrations::shell_quote(&script.to_string_lossy())
    );
    let output = Command::new("/bin/zsh")
        .args(["-dfc", &command])
        .env("BELUGA_USER_ZDOTDIR", &fixture.0)
        .env("EXPECTED_ZDOTDIR", &fixture.0)
        .env("BELUGA_INTEGRATION_ZDOTDIR", fixture.path("integration"))
        .env("BELUGA_ACTIVE", "1")
        .env("BELUGA_SESSION_ID", "offline")
        .env("BELUGA_BIN", helper)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("\x1b]697;NewCmd=offline\x07"));
}
