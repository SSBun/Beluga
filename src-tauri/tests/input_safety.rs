use beluga::input_safety::{
    connect_bounded, frontend_lease_fresh, leased_intercepts, read_message, BoundedSocket,
    InterceptLease, Notifications, PtyInput, PtyQueue, FRONTEND_LEASE, HELPER_LEASE, IO_BUDGET,
    MAX_FRAME,
};
use serde_json::json;
use std::{
    io::{BufReader, Read, Write},
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::{
            net::{UnixListener, UnixStream},
            process::CommandExt,
        },
    },
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

fn small_socket_buffers(stream: &UnixStream) {
    let bytes = 4096i32;
    assert_eq!(
        unsafe {
            libc::setsockopt(
                stream.as_raw_fd(),
                libc::SOL_SOCKET,
                libc::SO_SNDBUF,
                (&bytes as *const i32).cast(),
                std::mem::size_of_val(&bytes) as _,
            )
        },
        0
    );
}

#[test]
fn a_stalled_broker_cannot_hold_a_socket_writer_indefinitely() {
    let (stream, _not_reading) = UnixStream::pair().unwrap();
    small_socket_buffers(&stream);
    let writer = BoundedSocket::new(stream);
    let started = Instant::now();
    assert!(writer
        .send_frame(&vec![b'x'; MAX_FRAME], IO_BUDGET)
        .is_err());
    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(!writer.alive());
}

#[test]
fn notification_producers_fail_open_without_waiting_for_the_broker() {
    let (stream, _not_reading) = UnixStream::pair().unwrap();
    small_socket_buffers(&stream);
    let sender = Notifications::new(stream);
    let payload = "x".repeat(64 * 1024);
    let started = Instant::now();
    let mut refused = false;
    for _ in 0..128 {
        if !sender.send(json!({"kind":"buffer","buffer":payload})) {
            refused = true;
            break;
        }
    }
    assert!(refused);
    assert!(!sender.alive());
    assert!(started.elapsed() < Duration::from_secs(1));
}

#[test]
fn disconnected_and_oversized_frames_disable_transport() {
    let (stream, peer) = UnixStream::pair().unwrap();
    drop(peer);
    let writer = BoundedSocket::new(stream);
    assert!(writer.send(&json!({"kind":"key"})).is_err());
    assert!(!writer.alive());
    let (stream, _peer) = UnixStream::pair().unwrap();
    let writer = BoundedSocket::new(stream);
    assert!(writer
        .send_frame(&vec![0; MAX_FRAME + 1], IO_BUDGET)
        .is_err());
    assert!(!writer.alive());
}

#[test]
fn framing_is_bounded_before_parsing_or_allocating_an_unlimited_line() {
    assert!(
        read_message(&mut BufReader::new(&b"{\"kind\":\"key\"}\n"[..]))
            .unwrap()
            .is_some()
    );
    assert!(read_message(&mut BufReader::new(&b"{\"kind\":\"key\"}"[..])).is_err());
    assert!(read_message(&mut BufReader::new(&vec![b'x'; MAX_FRAME + 2][..])).is_err());
    assert!(read_message(&mut BufReader::new(&b""[..]))
        .unwrap()
        .is_none());
}

#[test]
fn a_stalled_or_missing_frontend_cannot_keep_renewing_helper_interception() {
    let now = Instant::now();
    assert!(!frontend_lease_fresh(None, now));
    assert!(frontend_lease_fresh(Some(now), now + FRONTEND_LEASE / 2));
    assert!(!frontend_lease_fresh(Some(now), now + FRONTEND_LEASE));
    assert!(!frontend_lease_fresh(
        Some(now + Duration::from_secs(1)),
        now
    ));
}

#[test]
fn helper_lease_expires_even_when_the_socket_stays_open() {
    let now = Instant::now();
    let mut lease = InterceptLease::default();
    lease.renew(
        json!({"leaseMs":99_999,"interceptBoundKeystrokes":true}),
        now,
    );
    assert!(lease.current(now + HELPER_LEASE / 2).is_some());
    assert!(lease.current(now + HELPER_LEASE).is_none());
    lease.renew(json!({"interceptBoundKeystrokes":true}), now);
    assert!(lease.current(now).is_none());
    lease.renew(json!({"leaseMs":200,"interceptGlobalKeystrokes":true}), now);
    lease.revoke();
    assert!(lease.current(now).is_none());
}

#[test]
fn revoked_permission_or_expired_frontend_disables_all_interception() {
    let request = json!({"interceptBoundKeystrokes":true,"interceptGlobalKeystrokes":true});
    let revoked = leased_intercepts(&request, false, true);
    assert_eq!(revoked["interceptBoundKeystrokes"], false);
    assert_eq!(revoked["interceptGlobalKeystrokes"], false);
    assert_eq!(revoked["leaseMs"], 0);
    let hidden = leased_intercepts(&request, true, false);
    assert_eq!(hidden["interceptBoundKeystrokes"], false);
    assert_eq!(hidden["interceptGlobalKeystrokes"], true);
    assert!(hidden["leaseMs"].as_u64().unwrap() <= HELPER_LEASE.as_millis() as u64);
    let normal = leased_intercepts(&request, true, true);
    assert_eq!(normal["interceptBoundKeystrokes"], true);
}

struct FakeTty {
    master: OwnedFd,
    slave: OwnedFd,
}
impl FakeTty {
    fn new() -> Self {
        let (mut master, mut slave) = (-1, -1);
        assert_eq!(
            unsafe {
                libc::openpty(
                    &mut master,
                    &mut slave,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                )
            },
            0
        );
        Self {
            master: unsafe { OwnedFd::from_raw_fd(master) },
            slave: unsafe { OwnedFd::from_raw_fd(slave) },
        }
    }
    fn modes(&self) -> libc::termios {
        let mut modes = unsafe { std::mem::zeroed() };
        assert_eq!(
            unsafe { libc::tcgetattr(self.slave.as_raw_fd(), &mut modes) },
            0
        );
        modes
    }
    fn make_raw(&self) {
        let mut modes = self.modes();
        unsafe {
            libc::cfmakeraw(&mut modes);
        }
        assert_eq!(
            unsafe { libc::tcsetattr(self.slave.as_raw_fd(), libc::TCSANOW, &modes) },
            0
        );
    }
    fn assert_modes(&self, expected: &libc::termios) {
        let modes = self.modes();
        assert_eq!(modes.c_iflag, expected.c_iflag);
        assert_eq!(modes.c_oflag, expected.c_oflag);
        assert_eq!(modes.c_cflag, expected.c_cflag);
        // Darwin sets PENDIN when switching back to canonical input. It is
        // transient kernel retype state, not a requested terminal mode.
        assert_eq!(
            modes.c_lflag & !libc::PENDIN,
            expected.c_lflag & !libc::PENDIN
        );
        assert_eq!(modes.c_cc, expected.c_cc);
    }
}

#[test]
fn darwin_raw_to_cooked_roundtrip_preserves_modes_and_marks_pending_retype() {
    let tty = FakeTty::new();
    let original = tty.modes();
    tty.make_raw();
    assert_eq!(
        unsafe { libc::tcsetattr(tty.slave.as_raw_fd(), libc::TCSANOW, &original) },
        0
    );
    let restored = tty.modes();
    tty.assert_modes(&original);
    assert_eq!(restored.c_lflag & libc::PENDIN, libc::PENDIN);
}

#[test]
fn child_pty_backpressure_returns_partial_progress_instead_of_blocking_input() {
    let tty = FakeTty::new();
    tty.make_raw();
    let writer = PtyInput::from_master(tty.master.as_raw_fd()).unwrap();
    let data = vec![b'x'; 1024 * 1024];
    let started = Instant::now();
    let progress = writer.write_some(&data, IO_BUDGET).unwrap();
    assert!(progress > 0 && progress < data.len());
    assert!(started.elapsed() < Duration::from_secs(1));
    assert!(writer.write_some(&data[progress..], IO_BUDGET).is_err());
}

#[test]
fn retained_pty_input_is_delivered_byte_exactly_after_backpressure_clears() {
    let tty = FakeTty::new();
    tty.make_raw();
    let writer = PtyInput::from_master(tty.master.as_raw_fd()).unwrap();
    let expected = (0..65536)
        .map(|index| (index % 251) as u8)
        .collect::<Vec<_>>();
    let mut received = std::fs::File::from(tty.slave.try_clone().unwrap());
    let count = expected.len();
    let consumer = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(100));
        let mut bytes = vec![0; count];
        // Only the isolated child PTY is read, with a bounded wait for every chunk.
        let mut offset = 0;
        let deadline = Instant::now() + Duration::from_secs(2);
        while offset < count {
            beluga::input_safety::wait_ready(received.as_raw_fd(), libc::POLLIN, deadline).unwrap();
            let read = received.read(&mut bytes[offset..]).unwrap();
            assert!(read > 0);
            offset += read;
        }
        bytes
    });
    let mut offset = 0;
    let deadline = Instant::now() + Duration::from_secs(2);
    while offset < expected.len() {
        assert!(Instant::now() < deadline);
        match writer.write_some(&expected[offset..], Duration::from_millis(20)) {
            Ok(count) => offset += count,
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock
                ) => {}
            Err(error) => panic!("PTY write failed: {error}"),
        }
    }
    assert_eq!(consumer.join().unwrap(), expected);
}

#[test]
fn pty_queue_preserves_complete_insertions_and_following_raw_input() {
    let tty = FakeTty::new();
    tty.make_raw();
    let queue = PtyQueue::new(PtyInput::from_master(tty.master.as_raw_fd()).unwrap());
    let insertion = vec![b'x'; 65536];
    assert!(queue.enqueue(&insertion));
    assert!(queue.enqueue(b"\x1b[Araw-input"));
    let mut expected = insertion;
    expected.extend_from_slice(b"\x1b[Araw-input");
    std::thread::sleep(Duration::from_millis(100));
    let mut reader = std::fs::File::from(tty.slave.try_clone().unwrap());
    let mut received = vec![0; expected.len()];
    let mut offset = 0;
    let deadline = Instant::now() + Duration::from_secs(2);
    while offset < received.len() {
        beluga::input_safety::wait_ready(reader.as_raw_fd(), libc::POLLIN, deadline).unwrap();
        let count = reader.read(&mut received[offset..]).unwrap();
        assert!(count > 0);
        offset += count;
    }
    assert_eq!(received, expected);
}

#[test]
fn full_pty_queue_rejects_an_entire_insertion_without_blocking() {
    let tty = FakeTty::new();
    tty.make_raw();
    let queue = PtyQueue::new(PtyInput::from_master(tty.master.as_raw_fd()).unwrap());
    assert!(queue.enqueue(&vec![b'x'; MAX_FRAME]));
    let started = Instant::now();
    assert!(!queue.enqueue(b"must-not-be-partially-inserted"));
    assert!(started.elapsed() < Duration::from_millis(500));
}

struct IsolatedProcess(Child);
impl std::ops::Deref for IsolatedProcess {
    type Target = Child;
    fn deref(&self) -> &Child {
        &self.0
    }
}
impl std::ops::DerefMut for IsolatedProcess {
    fn deref_mut(&mut self) -> &mut Child {
        &mut self.0
    }
}
impl Drop for IsolatedProcess {
    fn drop(&mut self) {
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}

fn finish(child: &mut Child) {
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(status.success());
            break;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("TTY guardian did not exit");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn guardian(tty: &FakeTty, stdin: Stdio) -> IsolatedProcess {
    let stdout = tty.slave.try_clone().unwrap();
    let mut child = IsolatedProcess(
        Command::new(env!("CARGO_BIN_EXE_beluga-term"))
            .arg("--tty-guard")
            .process_group(0)
            .stdin(stdin)
            .stdout(Stdio::from(stdout))
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let stderr = child.stderr.as_mut().unwrap();
    beluga::input_safety::wait_ready(
        stderr.as_raw_fd(),
        libc::POLLIN,
        Instant::now() + beluga::terminal_guard::GUARD_STARTUP_BUDGET,
    )
    .unwrap();
    let mut ready = [0u8];
    stderr.read_exact(&mut ready).unwrap();
    assert_eq!(&ready, b"R");
    child
}

#[test]
fn guardian_restores_original_terminal_after_normal_parent_disconnect() {
    let tty = FakeTty::new();
    let original = tty.modes();
    let mut guard = guardian(&tty, Stdio::piped());
    tty.make_raw();
    drop(guard.stdin.take());
    finish(&mut guard);
    tty.assert_modes(&original);
    beluga::input_safety::wait_ready(
        tty.master.as_raw_fd(),
        libc::POLLIN,
        Instant::now() + Duration::from_secs(1),
    )
    .unwrap();
    let mut output = std::fs::File::from(tty.master.try_clone().unwrap());
    let mut bytes = [0u8; 512];
    let count = output.read(&mut bytes).unwrap();
    for reset in [
        b"\x1b[?1000l".as_slice(),
        b"\x1b[?1004l".as_slice(),
        b"\x1b[?2004l".as_slice(),
    ] {
        assert!(bytes[..count]
            .windows(reset.len())
            .any(|part| part == reset));
    }
}

#[test]
fn guardian_restores_terminal_when_the_only_lifeline_owner_is_killed() {
    let tty = FakeTty::new();
    let original = tty.modes();
    let (reader, writer) = UnixStream::pair().unwrap();
    let mut parent = IsolatedProcess(
        Command::new("/bin/sleep")
            .arg("30")
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::from(OwnedFd::from(writer)))
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let mut guard = guardian(&tty, Stdio::from(OwnedFd::from(reader)));
    tty.make_raw();
    parent.kill().unwrap();
    parent.wait().unwrap();
    finish(&mut guard);
    tty.assert_modes(&original);
}

#[test]
fn guardian_restores_after_the_lifeline_owner_exits_normally() {
    let tty = FakeTty::new();
    let original = tty.modes();
    let (reader, writer) = UnixStream::pair().unwrap();
    let mut parent = IsolatedProcess(
        Command::new("/bin/sh")
            .args(["-c", "IFS= read -r trigger"])
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::from(OwnedFd::from(writer)))
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let mut guard = guardian(&tty, Stdio::from(OwnedFd::from(reader)));
    tty.make_raw();
    parent.stdin.take().unwrap().write_all(b"exit\n").unwrap();
    assert!(parent.wait().unwrap().success());
    finish(&mut guard);
    tty.assert_modes(&original);
}

#[test]
fn a_non_tty_launch_falls_back_to_a_regular_shell_without_recursive_integration() {
    // Pipes only: this test never connects a helper to the user's keyboard or terminal.
    let dir = std::env::temp_dir().join(format!("beluga-fallback-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join(".zshenv"), "").unwrap();
    std::fs::write(dir.join(".zshrc"), "").unwrap();
    let mut shell = IsolatedProcess(
        Command::new(env!("CARGO_BIN_EXE_beluga-term"))
            .env("ZDOTDIR", &dir)
            .env("HISTFILE", "/dev/null")
            .env("TERM_PROGRAM", "beluga-isolated-test")
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    shell
        .stdin
        .take()
        .unwrap()
        .write_all(b"printf 'BELUGA_FALLBACK:%s\\n' \"$BELUGA_ACTIVE\"\nexit\n")
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = shell.try_wait().unwrap() {
            assert!(status.success());
            break;
        }
        assert!(
            Instant::now() < deadline,
            "Regular-shell fallback did not exit"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    let mut output = String::new();
    shell
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut output)
        .unwrap();
    assert!(output.contains("BELUGA_FALLBACK:1"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn development_uses_the_cargo_helper_and_never_a_stale_resource_copy() {
    let root = std::env::temp_dir().join(format!("beluga-helper-{}", uuid::Uuid::new_v4()));
    let directory = root.join("target/debug");
    std::fs::create_dir_all(directory.join("bin")).unwrap();
    let sibling = directory.join("beluga-term");
    std::fs::write(&sibling, b"current helper").unwrap();
    std::fs::write(directory.join("bin/beluga-term"), b"stale resource helper").unwrap();
    let executable = directory.join("Beluga");
    assert_eq!(
        beluga::integrations::terminal_helper(&executable),
        Some(sibling.clone())
    );
    std::fs::remove_file(sibling).unwrap();
    assert_eq!(beluga::integrations::terminal_helper(&executable), None);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_application_bundle_uses_only_its_bundled_resource_helper() {
    let root = std::env::temp_dir().join(format!("beluga-bundle-helper-{}", uuid::Uuid::new_v4()));
    let contents = root.join("Beluga.app/Contents");
    std::fs::create_dir_all(contents.join("MacOS")).unwrap();
    std::fs::write(contents.join("MacOS/beluga-term"), b"unselected sibling").unwrap();
    let executable = contents.join("MacOS/Beluga");
    assert_eq!(beluga::integrations::terminal_helper(&executable), None);
    std::fs::create_dir_all(contents.join("Resources/bin")).unwrap();
    let helper = contents.join("Resources/bin/beluga-term");
    std::fs::write(&helper, b"bundled helper").unwrap();
    assert_eq!(
        beluga::integrations::terminal_helper(&executable),
        Some(helper)
    );
    std::fs::remove_dir_all(root).unwrap();
}

fn terminal_marker(output: &mut std::fs::File, pending: &mut Vec<u8>, marker: &[u8]) {
    let deadline = Instant::now() + Duration::from_secs(6);
    loop {
        if let Some(index) = pending
            .windows(marker.len())
            .position(|part| part == marker)
        {
            pending.drain(..index + marker.len());
            return;
        }
        beluga::input_safety::wait_ready(output.as_raw_fd(), libc::POLLIN, deadline).unwrap();
        let mut bytes = [0; 8192];
        let count = output.read(&mut bytes).unwrap();
        assert!(count > 0, "Isolated terminal closed unexpectedly");
        pending.extend_from_slice(&bytes[..count]);
        assert!(
            pending.len() < MAX_FRAME,
            "Unexpected terminal output volume"
        );
    }
}

#[test]
fn application_disconnect_preserves_the_running_command_and_existing_terminal() {
    let tty = FakeTty::new();
    let dimensions = libc::winsize {
        ws_row: 24,
        ws_col: 80,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    assert_eq!(
        unsafe { libc::ioctl(tty.slave.as_raw_fd(), libc::TIOCSWINSZ, &dimensions) },
        0
    );
    let home =
        std::path::PathBuf::from("/tmp").join(format!("bq-{}", uuid::Uuid::new_v4().simple()));
    let data = beluga::integrations::application_data_dir(&home);
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(
        home.join(".zshrc"),
        "function user_hook() { :; }\nprecmd_functions+=(user_hook)\n",
    )
    .unwrap();
    let listener = UnixListener::bind(data.join("broker.sock")).unwrap();
    let mut helper = IsolatedProcess(
        Command::new(env!("CARGO_BIN_EXE_beluga-term"))
            .env_clear()
            .env("HOME", &home)
            .env("ZDOTDIR", &home)
            .env("PATH", "/usr/bin:/bin:/usr/sbin:/sbin")
            .env("TERM", "xterm-256color")
            .env("TERM_PROGRAM", "beluga-isolated-test")
            .env("HISTFILE", "/dev/null")
            .process_group(0)
            .stdin(Stdio::from(tty.slave.try_clone().unwrap()))
            .stdout(Stdio::from(tty.slave.try_clone().unwrap()))
            .stderr(Stdio::from(tty.slave.try_clone().unwrap()))
            .spawn()
            .unwrap(),
    );
    beluga::input_safety::wait_ready(
        listener.as_raw_fd(),
        libc::POLLIN,
        Instant::now() + Duration::from_secs(5),
    )
    .unwrap();
    let (mut broker, _) = listener.accept().unwrap();
    broker
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    let mut notifications = BufReader::new(broker.try_clone().unwrap());
    let mut input = std::fs::File::from(tty.master.try_clone().unwrap());
    let mut output = std::fs::File::from(tty.master.try_clone().unwrap());
    let mut pending = Vec::new();
    input
        .write_all(b"printf 'READY:%d\\n' \"$((6*7))\"\r")
        .unwrap();
    terminal_marker(&mut output, &mut pending, b"READY:42");
    // The running command revokes the old lease. Issue a new one at the next prompt.
    terminal_marker(&mut output, &mut pending, b"\x1b]697;NewCmd=");
    writeln!(broker, "{}", json!({"kind":"intercept","value":{"leaseMs":400,"interceptBoundKeystrokes":true,"actionList":{"actions":[{"identifier":"capture-test","defaultBindings":["ctrl+x"]}]}}})).unwrap();
    std::thread::sleep(Duration::from_millis(60));
    input.write_all(&[24]).unwrap();
    loop {
        let event = read_message(&mut notifications).unwrap().unwrap();
        if event["kind"] == "key" {
            assert_eq!(event["action"], "capture-test");
            break;
        }
    }
    input.write_all(b"/bin/sh -c 'printf \"RUN:%d\\n\" \"$((20+3))\"; IFS= read -r resume; printf \"RAW:%d\\n\" \"${#resume}\"; printf \"SURVIVED:%d\\n\" \"$((40+2))\"'\r").unwrap();
    terminal_marker(&mut output, &mut pending, b"RUN:23");
    broker.shutdown(std::net::Shutdown::Both).unwrap();
    drop(notifications);
    drop(broker);
    drop(listener);
    // The user's foreground command must retain its PTY and receive input after quit.
    // Focus tracking stays active so a pane switch during downtime is preserved.
    input.write_all(b"\x1b[O\x18continue\r").unwrap();
    terminal_marker(&mut output, &mut pending, b"RAW:9");
    terminal_marker(&mut output, &mut pending, b"SURVIVED:42");
    input.write_all(b"printf 'HOOK:%d USER:%d\\n' \"${+functions[_beluga_precmd]}\" \"${precmd_functions[(Ie)user_hook]}\"\r").unwrap();
    terminal_marker(&mut output, &mut pending, b"HOOK:1 USER:1");
    input.write_all(b"cd /\r").unwrap();
    terminal_marker(&mut output, &mut pending, b"\x1b]697;Dir=/\x07");
    input.write_all(b"\x1b[Ils offline").unwrap();
    terminal_marker(&mut output, &mut pending, b"ls offline");

    std::fs::remove_file(data.join("broker.sock")).unwrap();
    let listener = UnixListener::bind(data.join("broker.sock")).unwrap();
    beluga::input_safety::wait_ready(
        listener.as_raw_fd(),
        libc::POLLIN,
        Instant::now() + Duration::from_secs(6),
    )
    .unwrap();
    let (stream, _) = listener.accept().unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    let mut reader = BufReader::new(stream);
    let focus = read_message(&mut reader).unwrap().unwrap();
    assert_eq!(focus["kind"], "focus");
    assert_eq!(focus["focused"], true);
    let prompt = read_message(&mut reader).unwrap().unwrap();
    assert_eq!(prompt["kind"], "buffer");
    assert_eq!(prompt["sessionId"], focus["sessionId"]);
    assert_eq!(prompt["context"]["currentWorkingDirectory"], "/");
    assert_eq!(prompt["buffer"], "ls offline");
    input.write_all(b"\x15exit\r").unwrap();
    finish(&mut helper);
    std::fs::remove_dir_all(home).unwrap();
}

#[test]
fn broker_connection_failure_is_bounded() {
    let path = std::path::Path::new("/tmp").join(format!("beluga-{}.sock", uuid::Uuid::new_v4()));
    let started = Instant::now();
    assert!(connect_bounded(&path, IO_BUDGET).is_err());
    assert!(started.elapsed() < Duration::from_secs(1));
    let server = UnixListener::bind(&path).unwrap();
    assert!(connect_bounded(&path, IO_BUDGET).is_ok());
    drop(server);
    std::fs::remove_file(path).unwrap();
}
