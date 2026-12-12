//! Completion generators belong to the application, never to the user's terminal.
use crate::input_safety::{read_message, MAX_FRAME};
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    io::{self, BufReader},
    os::fd::AsRawFd,
    os::unix::process::CommandExt,
    path::Path,
    process::{Child, Command, ExitStatus, Stdio},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWriteExt},
    process::ChildStdin,
};

#[derive(Default)]
pub struct GeneratorOwner {
    stopped: AtomicBool,
    next: AtomicU64,
    lifelines: Mutex<HashMap<u64, Option<ChildStdin>>>,
}
struct Reservation<'a> {
    owner: &'a GeneratorOwner,
    id: u64,
}
impl GeneratorOwner {
    pub fn stop(&self) {
        self.stopped.store(true, Ordering::Release);
        let pipes = std::mem::take(&mut *self.lifelines.lock());
        drop(pipes);
    }
    fn reserve(&self) -> Result<Reservation<'_>, String> {
        let mut pipes = self.lifelines.lock();
        if self.stopped.load(Ordering::Acquire) {
            return Err("Beluga is shutting down".into());
        }
        if pipes.len() >= 16 {
            return Err("Completion generator limit reached".into());
        }
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        pipes.insert(id, None);
        Ok(Reservation { owner: self, id })
    }
}
impl Reservation<'_> {
    fn attach(&self, pipe: ChildStdin) -> Result<(), String> {
        let mut pipes = self.owner.lifelines.lock();
        if self.owner.stopped.load(Ordering::Acquire) {
            return Err("Beluga is shutting down".into());
        }
        let slot = pipes.get_mut(&self.id).ok_or("Beluga is shutting down")?;
        *slot = Some(pipe);
        Ok(())
    }
}
impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        self.owner.lifelines.lock().remove(&self.id);
    }
}

async fn read_output(reader: impl AsyncRead + Unpin) -> Result<Vec<u8>, String> {
    let mut output = Vec::new();
    reader
        .take((MAX_FRAME + 1) as u64)
        .read_to_end(&mut output)
        .await
        .map_err(|e| e.to_string())?;
    if output.len() > MAX_FRAME {
        return Err("Completion generator output limit exceeded".into());
    }
    Ok(output)
}

pub async fn run(
    value: &Value,
    helper: &Path,
    owner: &GeneratorOwner,
    budget: Duration,
) -> Result<Value, String> {
    let reservation = owner.reserve()?;
    let mut frame = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    if frame.len() > MAX_FRAME {
        return Err("Generator request exceeds the message limit".into());
    }
    frame.push(b'\n');
    // Do not kill the supervisor when its future is dropped: EOF is its cleanup
    // signal, including when the entire application dies without running Drop.
    let mut supervisor = tokio::process::Command::new(helper);
    supervisor
        .arg("--process-guard")
        .kill_on_drop(false)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    supervisor.as_std_mut().process_group(0);
    let mut guard = supervisor.spawn().map_err(|e| e.to_string())?;
    let operation = async {
        let mut pipe = guard
            .stdin
            .take()
            .ok_or("Generator lifeline is unavailable")?;
        pipe.write_all(&frame).await.map_err(|e| e.to_string())?;
        reservation.attach(pipe)?;
        let stdout = guard
            .stdout
            .take()
            .ok_or("Generator stdout is unavailable")?;
        let stderr = guard
            .stderr
            .take()
            .ok_or("Generator stderr is unavailable")?;
        let (status, stdout, stderr) = tokio::try_join!(
            async { guard.wait().await.map_err(|e| e.to_string()) },
            read_output(stdout),
            read_output(stderr),
        )?;
        Ok(
            json!({"stdout":String::from_utf8_lossy(&stdout),"stderr":String::from_utf8_lossy(&stderr),"exitCode":status.code().unwrap_or(-1)}),
        )
    };
    tokio::time::timeout(budget, operation)
        .await
        .map_err(|_| "Completion generator timed out".to_owned())?
}

struct JobGroup {
    child: Child,
    armed: bool,
}
impl JobGroup {
    fn stop(&mut self) {
        if self.armed {
            // The leader is not reaped until after this signal, so its PID cannot
            // be reused for an unrelated process group between observation and kill.
            unsafe {
                libc::kill(-(self.child.id() as i32), libc::SIGKILL);
            }
            self.armed = false;
        }
    }
}
impl Drop for JobGroup {
    fn drop(&mut self) {
        self.stop();
        let deadline = Instant::now() + Duration::from_millis(200);
        while Instant::now() < deadline {
            if !matches!(self.child.try_wait(), Ok(None)) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

pub fn watch_parent() -> io::Result<ExitStatus> {
    let input = io::stdin();
    let mut reader = BufReader::new(input.lock());
    let value = read_message(&mut reader)?
        .ok_or_else(|| io::Error::other("Generator owner disconnected"))?;
    let mut preflight = libc::pollfd {
        fd: reader.get_ref().as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    let ready = unsafe { libc::poll(&mut preflight, 1, 0) };
    if ready != 0 || !reader.buffer().is_empty() {
        return Err(io::Error::other(
            "Generator owner disconnected before launch",
        ));
    }
    let executable = value["executable"]
        .as_str()
        .ok_or_else(|| io::Error::other("Missing generator executable"))?;
    let mut command = Command::new(executable);
    command.args(
        value["arguments"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str),
    );
    if let Some(cwd) = value["workingDirectory"].as_str() {
        command.current_dir(cwd);
    }
    for entry in value["env"].as_array().into_iter().flatten() {
        if let Some(key) = entry["key"].as_str() {
            if let Some(value) = entry["value"].as_str() {
                command.env(key, value);
            } else {
                command.env_remove(key);
            }
        }
    }
    command
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    let mut group = JobGroup {
        child: command.spawn()?,
        armed: true,
    };
    loop {
        let mut info = std::mem::MaybeUninit::<libc::siginfo_t>::zeroed();
        let result = unsafe {
            libc::waitid(
                libc::P_PID,
                group.child.id(),
                info.as_mut_ptr(),
                libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
            )
        };
        if result < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            if error.raw_os_error() == Some(libc::ECHILD) {
                group.armed = false;
            }
            return Err(error);
        }
        let ended = unsafe { info.assume_init().si_signo == libc::SIGCHLD };
        let mut poll = libc::pollfd {
            fd: reader.get_ref().as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let ready = unsafe { libc::poll(&mut poll, 1, if ended { 0 } else { 20 }) };
        let disconnected = !reader.buffer().is_empty()
            || ready > 0
            || (ready < 0 && io::Error::last_os_error().kind() != io::ErrorKind::Interrupted);
        if ended || disconnected {
            group.stop();
            let deadline = Instant::now() + Duration::from_millis(200);
            loop {
                if let Some(status) = group.child.try_wait()? {
                    return Ok(status);
                }
                if Instant::now() >= deadline {
                    return Err(io::Error::other("Generator did not terminate"));
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }
}
