use parking_lot::Mutex;
use serde_json::Value;
use std::{
    io::{self, BufRead, Read, Write},
    net::Shutdown,
    os::{
        fd::{AsRawFd, FromRawFd, IntoRawFd, OwnedFd},
        unix::{ffi::OsStrExt, net::UnixStream},
    },
    path::Path,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{self, SyncSender, TrySendError},
        Arc,
    },
    time::{Duration, Instant},
};

pub const IO_BUDGET: Duration = Duration::from_millis(80);
pub const HELPER_LEASE: Duration = Duration::from_millis(400);
pub const FRONTEND_LEASE: Duration = Duration::from_millis(1500);
pub const MAX_FRAME: usize = 1024 * 1024;

pub fn frontend_lease_fresh(updated: Option<Instant>, now: Instant) -> bool {
    updated.is_some_and(|updated| {
        now.checked_duration_since(updated)
            .is_some_and(|elapsed| elapsed < FRONTEND_LEASE)
    })
}

pub fn leased_intercepts(request: &Value, allowed: bool, panel_visible: bool) -> Value {
    let mut value = request
        .as_object()
        .cloned()
        .map(Value::Object)
        .unwrap_or_else(|| serde_json::json!({}));
    value["interceptBoundKeystrokes"] = serde_json::json!(
        allowed && panel_visible && request["interceptBoundKeystrokes"].as_bool() == Some(true)
    );
    value["interceptGlobalKeystrokes"] =
        serde_json::json!(allowed && request["interceptGlobalKeystrokes"].as_bool() == Some(true));
    value["leaseMs"] = serde_json::json!(if allowed {
        HELPER_LEASE.as_millis() as u64
    } else {
        0
    });
    value
}

fn timed_out() -> io::Error {
    io::Error::new(io::ErrorKind::TimedOut, "Completion transport timed out")
}

pub fn connect_bounded(path: &Path, budget: Duration) -> io::Result<UnixStream> {
    let bytes = path.as_os_str().as_bytes();
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    if bytes.is_empty() || bytes.contains(&0) || bytes.len() >= address.sun_path.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid broker socket path",
        ));
    }
    address.sun_family = libc::AF_UNIX as _;
    for (target, byte) in address.sun_path.iter_mut().zip(bytes) {
        *target = *byte as _;
    }
    let length = std::mem::offset_of!(libc::sockaddr_un, sun_path) + bytes.len() + 1;
    #[cfg(target_os = "macos")]
    {
        address.sun_len = length as u8;
    }
    let raw = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM, 0) };
    if raw < 0 {
        return Err(io::Error::last_os_error());
    }
    let fd = unsafe { OwnedFd::from_raw_fd(raw) };
    #[cfg(target_os = "macos")]
    {
        let enabled = 1i32;
        if unsafe {
            libc::setsockopt(
                raw,
                libc::SOL_SOCKET,
                libc::SO_NOSIGPIPE,
                (&enabled as *const i32).cast(),
                std::mem::size_of_val(&enabled) as _,
            )
        } < 0
        {
            return Err(io::Error::last_os_error());
        }
    }
    if unsafe { libc::fcntl(raw, libc::F_SETFD, libc::FD_CLOEXEC) } < 0
        || unsafe { libc::fcntl(raw, libc::F_SETFL, libc::O_NONBLOCK) } < 0
    {
        return Err(io::Error::last_os_error());
    }
    let result = unsafe {
        libc::connect(
            raw,
            (&address as *const libc::sockaddr_un).cast(),
            length as _,
        )
    };
    if result != 0 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(libc::EINPROGRESS) {
            return Err(error);
        }
        wait_ready(raw, libc::POLLOUT, Instant::now() + budget)?;
        let mut error = 0i32;
        let mut size = std::mem::size_of::<i32>() as libc::socklen_t;
        if unsafe {
            libc::getsockopt(
                raw,
                libc::SOL_SOCKET,
                libc::SO_ERROR,
                (&mut error as *mut i32).cast(),
                &mut size,
            )
        } < 0
        {
            return Err(io::Error::last_os_error());
        }
        if error != 0 {
            return Err(io::Error::from_raw_os_error(error));
        }
    }
    let flags = unsafe { libc::fcntl(raw, libc::F_GETFL) };
    if flags < 0 || unsafe { libc::fcntl(raw, libc::F_SETFL, flags & !libc::O_NONBLOCK) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { UnixStream::from_raw_fd(fd.into_raw_fd()) })
}

pub fn wait_ready(fd: i32, events: i16, deadline: Instant) -> io::Result<()> {
    loop {
        let remaining = deadline
            .checked_duration_since(Instant::now())
            .ok_or_else(timed_out)?;
        let mut poll = libc::pollfd {
            fd,
            events,
            revents: 0,
        };
        let timeout = remaining.as_millis().clamp(1, i32::MAX as u128) as i32;
        let result = unsafe { libc::poll(&mut poll, 1, timeout) };
        if result > 0 {
            if poll.revents & events != 0 {
                return Ok(());
            }
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "Input peer closed",
            ));
        }
        if result == 0 {
            return Err(timed_out());
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

pub fn read_message(reader: &mut impl BufRead) -> io::Result<Option<Value>> {
    let mut bytes = Vec::new();
    let count = reader
        .take((MAX_FRAME + 1) as u64)
        .read_until(b'\n', &mut bytes)?;
    if count == 0 {
        return Ok(None);
    }
    if count > MAX_FRAME || bytes.last() != Some(&b'\n') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid completion frame",
        ));
    }
    serde_json::from_slice(&bytes).map(Some).map_err(Into::into)
}

pub struct BoundedSocket {
    stream: UnixStream,
    writing: Mutex<()>,
    alive: AtomicBool,
}
impl BoundedSocket {
    pub fn new(stream: UnixStream) -> Self {
        Self {
            stream,
            writing: Mutex::new(()),
            alive: AtomicBool::new(true),
        }
    }
    pub fn alive(&self) -> bool {
        self.alive.load(Ordering::Acquire)
    }
    pub fn close(&self) {
        self.alive.store(false, Ordering::Release);
        let _ = self.stream.shutdown(Shutdown::Both);
    }
    pub fn send(&self, value: &Value) -> io::Result<()> {
        let mut bytes = serde_json::to_vec(value)?;
        bytes.push(b'\n');
        self.send_frame(&bytes, IO_BUDGET)
    }
    pub fn send_frame(&self, bytes: &[u8], budget: Duration) -> io::Result<()> {
        if !self.alive() || bytes.len() > MAX_FRAME {
            self.close();
            return Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "Completion transport unavailable",
            ));
        }
        let deadline = Instant::now() + budget;
        let Some(_guard) = self.writing.try_lock_for(budget) else {
            self.close();
            return Err(timed_out());
        };
        let result = (|| {
            let mut stream = &self.stream;
            let mut pending = bytes;
            while !pending.is_empty() {
                let remaining = deadline
                    .checked_duration_since(Instant::now())
                    .ok_or_else(timed_out)?;
                stream.set_write_timeout(Some(remaining))?;
                match stream.write(pending) {
                    Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                    Ok(count) => pending = &pending[count..],
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => return Err(error),
                }
            }
            Ok(())
        })();
        if result.is_err() {
            self.close();
        }
        result
    }
}

// Input and terminal-output threads never wait for the broker's socket writer.
#[derive(Clone)]
pub struct Notifications {
    sender: SyncSender<Vec<u8>>,
    socket: Arc<BoundedSocket>,
}
impl Notifications {
    pub fn new(stream: UnixStream) -> Self {
        let socket = Arc::new(BoundedSocket::new(stream));
        let (sender, receiver) = mpsc::sync_channel::<Vec<u8>>(32);
        let worker = socket.clone();
        std::thread::spawn(move || {
            for bytes in receiver {
                if worker.send_frame(&bytes, IO_BUDGET).is_err() {
                    break;
                }
            }
            worker.close();
        });
        Self { sender, socket }
    }
    pub fn alive(&self) -> bool {
        self.socket.alive()
    }
    pub fn close(&self) {
        self.socket.close();
    }
    pub fn send(&self, value: Value) -> bool {
        if !self.alive() {
            return false;
        }
        let Ok(mut bytes) = serde_json::to_vec(&value) else {
            self.close();
            return false;
        };
        bytes.push(b'\n');
        if bytes.len() > MAX_FRAME {
            self.close();
            return false;
        }
        match self.sender.try_send(bytes) {
            Ok(()) => true,
            Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) => {
                self.close();
                false
            }
        }
    }
}

// This descriptor belongs to the child PTY, never to the user's real terminal.
pub struct PtyInput {
    file: std::fs::File,
    writing: Mutex<()>,
}
impl PtyInput {
    pub fn from_master(fd: i32) -> io::Result<Self> {
        let raw = unsafe { libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 0) };
        if raw < 0 {
            return Err(io::Error::last_os_error());
        }
        let file = unsafe { std::fs::File::from_raw_fd(raw) };
        let flags = unsafe { libc::fcntl(raw, libc::F_GETFL) };
        if flags < 0 || unsafe { libc::fcntl(raw, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            file,
            writing: Mutex::new(()),
        })
    }
    // Return progress so callers can retain the unwritten suffix on backpressure.
    pub fn write_some(&self, bytes: &[u8], budget: Duration) -> io::Result<usize> {
        let deadline = Instant::now() + budget;
        let _guard = self.writing.try_lock_for(budget).ok_or_else(timed_out)?;
        let mut written = 0;
        let mut file = &self.file;
        while written < bytes.len() {
            match file.write(&bytes[written..]) {
                Ok(0) => {
                    return if written > 0 {
                        Ok(written)
                    } else {
                        Err(io::ErrorKind::WriteZero.into())
                    }
                }
                Ok(count) => written += count,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    if let Err(error) = wait_ready(self.file.as_raw_fd(), libc::POLLOUT, deadline) {
                        return if written > 0 { Ok(written) } else { Err(error) };
                    }
                }
                Err(error) => return if written > 0 { Ok(written) } else { Err(error) },
            }
            if Instant::now() >= deadline {
                return if written > 0 {
                    Ok(written)
                } else {
                    Err(timed_out())
                };
            }
        }
        Ok(written)
    }
}

struct PtyQueueState {
    bytes: AtomicUsize,
    alive: AtomicBool,
}
struct WriterLife(Arc<PtyQueueState>);
impl Drop for WriterLife {
    fn drop(&mut self) {
        self.0.alive.store(false, Ordering::Release);
    }
}

// A single writer preserves insertion/raw-input ordering even across partial PTY writes.
pub struct PtyQueue {
    sender: SyncSender<Vec<u8>>,
    state: Arc<PtyQueueState>,
}
impl PtyQueue {
    pub fn new(input: PtyInput) -> Self {
        let (sender, receiver) = mpsc::sync_channel::<Vec<u8>>(32);
        let state = Arc::new(PtyQueueState {
            bytes: AtomicUsize::new(0),
            alive: AtomicBool::new(true),
        });
        let worker = state.clone();
        std::thread::spawn(move || {
            let _life = WriterLife(worker.clone());
            for bytes in receiver {
                let mut offset = 0;
                while offset < bytes.len() {
                    if !worker.alive.load(Ordering::Acquire) {
                        return;
                    }
                    match input.write_some(&bytes[offset..], IO_BUDGET) {
                        Ok(count) => offset += count,
                        Err(error)
                            if matches!(
                                error.kind(),
                                io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
                            ) =>
                        {
                            continue
                        }
                        Err(_) => return,
                    }
                }
                worker.bytes.fetch_sub(bytes.len(), Ordering::AcqRel);
            }
        });
        Self { sender, state }
    }
    pub fn alive(&self) -> bool {
        self.state.alive.load(Ordering::Acquire)
    }
    pub fn enqueue(&self, bytes: &[u8]) -> bool {
        if bytes.is_empty() {
            return true;
        }
        if !self.alive()
            || self
                .state
                .bytes
                .fetch_update(Ordering::AcqRel, Ordering::Acquire, |queued| {
                    queued
                        .checked_add(bytes.len())
                        .filter(|total| *total <= MAX_FRAME)
                })
                .is_err()
        {
            return false;
        }
        match self.sender.try_send(bytes.to_vec()) {
            Ok(()) => true,
            Err(error) => {
                self.state.bytes.fetch_sub(bytes.len(), Ordering::AcqRel);
                if matches!(error, TrySendError::Disconnected(_)) {
                    self.state.alive.store(false, Ordering::Release);
                }
                false
            }
        }
    }
}

impl Drop for PtyQueue {
    fn drop(&mut self) {
        self.state.alive.store(false, Ordering::Release);
    }
}

#[derive(Default)]
pub struct InterceptLease {
    value: Value,
    until: Option<Instant>,
}
impl InterceptLease {
    pub fn renew(&mut self, value: Value, now: Instant) {
        let duration = value["leaseMs"]
            .as_u64()
            .map(Duration::from_millis)
            .unwrap_or_default()
            .min(HELPER_LEASE);
        self.value = value;
        self.until = now.checked_add(duration);
    }
    pub fn current(&self, now: Instant) -> Option<&Value> {
        self.until.filter(|until| now < *until).map(|_| &self.value)
    }
    pub fn revoke(&mut self) {
        self.until = None;
        self.value = Value::Null;
    }
}
