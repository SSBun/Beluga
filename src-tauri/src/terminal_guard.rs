use crate::input_safety::{wait_ready, IO_BUDGET};
use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Write},
    mem::ManuallyDrop,
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::{ffi::OsStrExt, fs::OpenOptionsExt, process::CommandExt},
    },
    process::{Child, ChildStdin, Command, Stdio},
    time::{Duration, Instant},
};

// Dynamic-loader/signature initialization happens before raw mode. Do not use
// the much shorter in-session I/O deadline for this one-time readiness check.
pub const GUARD_STARTUP_BUDGET: Duration = Duration::from_secs(3);

const RESET_INPUT: &[u8] =
    b"\x1b[?1000l\x1b[?1002l\x1b[?1003l\x1b[?1004l\x1b[?1006l\x1b[?1015l\x1b[?2004l";

// A separate open file description avoids changing O_NONBLOCK on the user's stdin.
struct TerminalRecovery {
    tty: File,
    original: libc::termios,
    restored: bool,
}
impl TerminalRecovery {
    fn capture(fd: i32) -> io::Result<Self> {
        let mut name = [0i8; 1024];
        let result = unsafe { libc::ttyname_r(fd, name.as_mut_ptr(), name.len()) };
        if result != 0 {
            return Err(io::Error::from_raw_os_error(result));
        }
        let name = unsafe { std::ffi::CStr::from_ptr(name.as_ptr()) };
        let path = std::ffi::OsStr::from_bytes(name.to_bytes());
        let tty = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOCTTY | libc::O_NONBLOCK | libc::O_CLOEXEC)
            .open(path)?;
        let mut original = unsafe { std::mem::zeroed() };
        if unsafe { libc::tcgetattr(tty.as_raw_fd(), &mut original) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            tty,
            original,
            restored: false,
        })
    }
    fn restore(&mut self) -> io::Result<()> {
        if self.restored {
            return Ok(());
        }
        // Restore modes before attempting any output: a full terminal must not delay this.
        if unsafe { libc::tcsetattr(self.tty.as_raw_fd(), libc::TCSANOW, &self.original) } != 0 {
            return Err(io::Error::last_os_error());
        }
        self.restored = true;
        let deadline = Instant::now() + IO_BUDGET;
        let mut bytes = RESET_INPUT;
        while !bytes.is_empty() {
            match self.tty.write(bytes) {
                Ok(0) => break,
                Ok(count) => bytes = &bytes[count..],
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    if wait_ready(self.tty.as_raw_fd(), libc::POLLOUT, deadline).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
            if Instant::now() >= deadline {
                break;
            }
        }
        Ok(())
    }
}
impl Drop for TerminalRecovery {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}

// No keyboard reads or event interception. Only watch the parent's private pipe.
pub fn watch_parent() -> io::Result<()> {
    unsafe {
        for signal in [
            libc::SIGINT,
            libc::SIGTERM,
            libc::SIGHUP,
            libc::SIGTTOU,
            libc::SIGTTIN,
        ] {
            libc::signal(signal, libc::SIG_IGN);
        }
    }
    let mut recovery = TerminalRecovery::capture(libc::STDOUT_FILENO)?;
    std::io::stderr().write_all(b"R")?;
    let mut byte = [0u8; 1];
    loop {
        match std::io::stdin().read(&mut byte) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    recovery.restore()
}

pub struct TtyGuardian {
    _child: Child,
    // The OS, not stack unwinding, closes this pipe at process death. The guardian
    // must restore modes only after every proxy/output thread has stopped.
    _lifeline: ManuallyDrop<ChildStdin>,
}
impl TtyGuardian {
    pub fn spawn() -> io::Result<Self> {
        let raw = unsafe { libc::fcntl(libc::STDIN_FILENO, libc::F_DUPFD_CLOEXEC, 0) };
        if raw < 0 {
            return Err(io::Error::last_os_error());
        }
        let tty = unsafe { File::from_raw_fd(raw) };
        let mut child = Command::new(std::env::current_exe()?)
            .arg("--tty-guard")
            .process_group(0)
            .stdin(Stdio::piped())
            .stdout(Stdio::from(tty))
            .stderr(Stdio::piped())
            .spawn()?;
        let ready = (|| {
            let stderr = child
                .stderr
                .as_mut()
                .ok_or_else(|| io::Error::other("TTY guardian unavailable"))?;
            wait_ready(
                stderr.as_raw_fd(),
                libc::POLLIN,
                Instant::now() + GUARD_STARTUP_BUDGET,
            )?;
            let mut byte = [0u8; 1];
            stderr.read_exact(&mut byte)?;
            if byte != *b"R" {
                return Err(io::Error::other("TTY guardian did not initialize"));
            }
            Ok(())
        })();
        if let Err(error) = ready {
            let _ = child.kill();
            let deadline = Instant::now() + Duration::from_millis(200);
            while Instant::now() < deadline {
                if !matches!(child.try_wait(), Ok(None)) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            return Err(error);
        }
        let lifeline = child
            .stdin
            .take()
            .ok_or_else(|| io::Error::other("TTY guardian lifeline unavailable"))?;
        Ok(Self {
            _child: child,
            _lifeline: ManuallyDrop::new(lifeline),
        })
    }
}
