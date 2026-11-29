//! Caffeinate process supervisor.
//!
//! Owns at most one child process. The contract:
//! - `enter(Mode::Off, _)` and `Drop` always kill the child.
//! - Switching modes kills the previous child and spawns a fresh one (caffeinate
//!   flags can't be changed in-place).
//! - `-w <our pid>` makes caffeinate watch its parent: even if cafe is
//!   SIGKILLed (no `Drop` runs), caffeinate exits by itself. `-t` is still
//!   honoured alongside it.

use std::io;
use std::process::{Child, Command, Stdio};

use crate::state::Mode;

/// Manages a single `caffeinate` child process.
pub struct Supervisor {
    child: Option<Child>,
    /// Binary path. Configurable so tests can substitute a stub.
    binary: String,
}

impl Supervisor {
    /// Create a supervisor backed by the system `caffeinate`.
    pub fn new() -> Self {
        Self::with_binary("/usr/bin/caffeinate".to_string())
    }

    fn with_binary(binary: String) -> Self {
        Self {
            child: None,
            binary,
        }
    }

    /// Transition to `mode`, optionally limited to `timeout_secs`. On spawn
    /// failure the supervisor is left disarmed.
    pub fn enter(&mut self, mode: Mode, timeout_secs: Option<u64>) -> io::Result<()> {
        // Stop first so a failed spawn can't leave a stale child running.
        self.stop();

        let Some(args) = caffeinate_command(mode, timeout_secs, std::process::id()) else {
            return Ok(());
        };
        let child = Command::new(&self.binary)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        self.child = Some(child);
        Ok(())
    }

    /// Kill and reap the current child, if any. Idempotent.
    pub fn stop(&mut self) {
        let Some(mut child) = self.child.take() else {
            return;
        };
        let _ = child.kill();
        let _ = child.wait();
    }

    /// True exactly once when a held child has exited on its own.
    pub fn take_exited(&mut self) -> bool {
        let exited = match self.child.as_mut() {
            None => false,
            // An unqueryable child is treated as gone to stay safe.
            Some(child) => !matches!(child.try_wait(), Ok(None)),
        };
        if exited {
            self.child = None;
        }
        exited
    }
}

fn caffeinate_command(mode: Mode, timeout_secs: Option<u64>, parent: u32) -> Option<Vec<String>> {
    let mut args: Vec<String> = mode
        .caffeinate_args()?
        .iter()
        .map(|s| s.to_string())
        .collect();
    if let Some(secs) = timeout_secs {
        args.extend(["-t".to_string(), secs.to_string()]);
    }
    args.extend(["-w".to_string(), parent.to_string()]);
    Some(args)
}

impl Drop for Supervisor {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    /// `yes` runs forever whatever operands it gets, so the stub goes through
    /// the real `enter()`.
    fn long_running() -> Supervisor {
        Supervisor::with_binary("/usr/bin/yes".into())
    }

    fn alive(pid: u32) -> bool {
        // SAFETY: signal 0 only probes for existence.
        unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
    }

    #[test]
    fn command_line_is_assembled() {
        assert_eq!(caffeinate_command(Mode::Off, Some(5), 7), None);
        assert_eq!(
            caffeinate_command(Mode::IdleOnly, None, 7).unwrap(),
            ["-i", "-w", "7"]
        );
        assert_eq!(
            caffeinate_command(Mode::IdleAndDisplay, Some(60), 7).unwrap(),
            ["-di", "-t", "60", "-w", "7"]
        );
    }

    #[test]
    fn enter_replaces_and_stops_the_child() {
        let mut s = long_running();
        s.enter(Mode::IdleOnly, None).unwrap();
        let first = s.child.as_ref().unwrap().id();
        s.enter(Mode::IdleAndDisplay, Some(60)).unwrap();
        let second = s.child.as_ref().unwrap().id();
        assert_ne!(first, second);
        assert!(!alive(first));
        s.enter(Mode::Off, None).unwrap();
        assert!(!alive(second));
    }

    #[test]
    fn drop_kills_child() {
        let mut s = long_running();
        s.enter(Mode::IdleOnly, None).unwrap();
        let pid = s.child.as_ref().unwrap().id();
        drop(s);
        assert!(!alive(pid));
    }

    #[test]
    fn exit_is_reported_once() {
        let mut s = Supervisor::with_binary("/usr/bin/true".into());
        s.enter(Mode::IdleOnly, None).unwrap();
        let start = Instant::now();
        while !s.take_exited() {
            assert!(start.elapsed() < Duration::from_secs(5));
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(!s.take_exited());
    }

    #[test]
    fn spawn_failure_reports_error_and_stays_disarmed() {
        let mut s = Supervisor::with_binary("/nonexistent/binary/xyz".into());
        assert!(s.enter(Mode::IdleOnly, None).is_err());
        assert!(s.child.is_none());
        assert!(!s.take_exited());
    }

    #[test]
    fn real_caffeinate_stays_up_until_stopped() {
        let mut s = Supervisor::new();
        s.enter(Mode::IdleOnly, Some(30)).unwrap();
        std::thread::sleep(Duration::from_millis(200));
        assert!(!s.take_exited());
        s.stop();
    }
}
