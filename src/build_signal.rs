//! Stopping a build: signal the process group it runs in.
//!
//! Builds run as `sh -c <cmd>` in their own process group, so a signal to
//! the group reaches cargo, make, compilers and test binaries the shell
//! started, not just the shell.

#[cfg(unix)]
use libc::pid_t;
#[cfg(unix)]
use std::io;
use std::process::Child;

/// How hard to stop the build.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Signal {
    /// Ask to exit (SIGTERM).
    Term,
    /// Force (SIGKILL), after the grace period.
    Kill,
}

/// Send `signal` to the build's process group. Failures are logged.
#[cfg(unix)]
pub(crate) fn signal_group(child: &Child, signal: Signal) {
    let sig = match signal {
        Signal::Term => libc::SIGTERM,
        Signal::Kill => libc::SIGKILL,
    };
    let Ok(pgid) = pid_t::try_from(child.id()) else {
        log::warn!("build: process id {} out of range", child.id());
        return;
    };
    // SAFETY: kill(2) takes no pointers; a negative pid addresses the process
    // group the build was spawned into (Command::process_group(0)).
    let rc = unsafe { libc::kill(-pgid, sig) };
    if rc != 0 {
        log::warn!("build: signalling process group {pgid}: {}", io::Error::last_os_error());
    }
}

/// Without process groups, stop the shell itself.
#[cfg(not(unix))]
pub(crate) fn signal_group(child: &mut Child, _signal: Signal) {
    if let Err(e) = child.kill() {
        log::warn!("build: stopping process {}: {e}", child.id());
    }
}
