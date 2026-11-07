//! Unix pseudo-terminal backend built on `forkpty` / `libc`.
//!
//! `forkpty()` forks a child with a fresh session whose controlling terminal is
//! a master pty fd; the child `execvp`s the requested command. Reads and writes
//! go through that master fd; terminal size is tuned with `ioctl(TIOCSWINSZ)`.

use std::error::Error;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::{Pty, PtySpec, ReadOutcome};

/// `struct winsize` from `<sys/ioctl.h>` — row/col counts plus optional pixel
/// extents (left as zero; shells rarely use them).
#[repr(C)]
#[derive(Clone, Copy)]
struct Winsize {
    ws_row: u16,
    ws_col: u16,
    ws_xpixel: u16,
    ws_ypixel: u16,
}

/// The Unix forkpty backend.
pub struct UnixPty {
    master_fd: c_int,
    pid: libc::pid_t,
    killed: AtomicBool,
    /// Cached exit code once the child has terminated, so [`Pty::try_wait`]
    /// (and the drain thread) can report it without reaping twice.
    exit_code: Arc<Mutex<Option<i32>>>,
}

impl UnixPty {
    pub fn new(spec: PtySpec) -> Result<Self, Box<dyn Error>> {
        if spec.rows == 0 || spec.cols == 0 {
            return Err("local PTY: rows and cols must be non-zero".into());
        }
        let command = CString::new(spec.command.clone())?;
        let mut argv: Vec<CString> = Vec::with_capacity(spec.args.len() + 1);
        argv.push(command);
        for arg in &spec.args {
            argv.push(CString::new(arg.as_str())?);
        }
        // execvp wants a NUL-terminated array of `*const c_char`; argv[0] is the
        // program name by convention, matching `command`.
        let mut argv_ptrs: Vec<*const c_char> = argv.iter().map(|c| c.as_ptr()).collect();
        argv_ptrs.push(ptr::null());

        // Inheritable environment: merge `spec.env` into the current environment.
        for (key, value) in &spec.env {
            std::env::set_var(key, value);
        }

        let mut master_fd: c_int = 0;
        let pid = unsafe {
            libc::forkpty(
                &mut master_fd,
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            )
        };
        if pid < 0 {
            return Err(format!("local PTY (forkpty): forkpty failed").into());
        }
        if pid == 0 {
            // Child: detach from the parent's session (forkpty may not have set
            // the controlling terminal reliably) and exec the command.
            unsafe {
                libc::setsid();
                libc::execvp(argv_ptrs[0], argv_ptrs.as_mut_ptr());
            }
            // Only reached if execvp failed.
            std::process::_exit(127);
        }

        // Parent: apply the initial terminal size.
        let size = Winsize {
            ws_row: spec.rows.min(u16::MAX as u16),
            ws_col: spec.cols.min(u16::MAX as u16),
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        unsafe { libc::ioctl(master_fd, libc::TIOCSWINSZ, &size) };

        Ok(Self {
            master_fd,
            pid,
            killed: AtomicBool::new(false),
            exit_code: Arc::new(Mutex::new(None)),
        })
    }

    /// Wait for the child, caching the exit code. Safe to call from any thread
    /// (WNOHANG: non-blocking, and the cached value short-circuits repeats).
    fn child_exit(&self) -> Option<i32> {
        if let Some(code) = *self.exit_code.lock().unwrap() {
            return Some(code);
        }
        let mut status: c_int = 0;
        let ret = unsafe { libc::waitpid(self.pid, &mut status, libc::WNOHANG) };
        if ret == self.pid {
            let code = if unsafe { libc::WIFEXITED(status) } {
                Some(unsafe { libc::WEXITSTATUS(status) } as i32)
            } else if unsafe { libc::WIFSIGNALED(status) } {
                Some(-(unsafe { libc::WTERMSIG(status) } as i32))
            } else {
                None
            };
            *self.exit_code.lock().unwrap() = code;
            code
        } else {
            None
        }
    }
}

impl Pty for UnixPty {
    fn write(&self, bytes: &[u8]) {
        if self.killed.load(Ordering::Relaxed) {
            return;
        }
        // Best-effort: a killed/gone child just drops the write.
        let _ = unsafe { libc::write(self.master_fd, bytes.as_ptr(), bytes.len()) };
    }

    fn resize(&self, rows: u16, cols: u16) {
        let size = Winsize {
            ws_row: rows.clamp(1, u16::MAX as u16),
            ws_col: cols.clamp(1, u16::MAX as u16),
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        unsafe { libc::ioctl(self.master_fd, libc::TIOCSWINSZ, &size) };
    }

    fn read(&self, buf: &mut [u8]) -> ReadOutcome {
        loop {
            let n =
                unsafe { libc::read(self.master_fd, buf.as_mut_ptr() as *mut c_char, buf.len()) };
            if n < 0 {
                let err = std::io::Error::last_os_error();
                match err.kind() {
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted => continue,
                    _ => return ReadOutcome::Ended,
                }
            }
            if n == 0 {
                // EOF: the slave side closed, which happens when the child exits.
                return ReadOutcome::Ended;
            }
            return ReadOutcome::Output(buf[..n as usize].to_vec());
        }
    }

    fn try_wait(&self) -> Option<i32> {
        self.child_exit()
    }

    fn kill(&self) {
        self.killed.store(true, Ordering::Relaxed);
        unsafe { libc::kill(self.pid, libc::SIGKILL) };
    }
}

impl Drop for UnixPty {
    fn drop(&mut self) {
        if !self.killed.load(Ordering::Relaxed) {
            unsafe { libc::kill(self.pid, libc::SIGKILL) };
        }
        // Reap so the process doesn't linger as a zombie.
        let mut status: c_int = 0;
        unsafe { libc::waitpid(self.pid, &mut status, 0) };
    }
}
