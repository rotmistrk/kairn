//! Build/test async runner — spawns shell command, parses errors into TaskOutput.

use std::io::{BufRead, BufReader, Read};
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use txv_core::run::Waker;

use crate::build_signal::{signal_group, Signal};
use crate::task_output::TaskOutput;
use crate::views::results::ResultEntry;

/// How long a stopped build gets to exit on SIGTERM before SIGKILL.
const TERM_GRACE: Duration = Duration::from_secs(2);
/// How often the build thread checks for exit or cancellation.
const POLL: Duration = Duration::from_millis(20);

/// Spawn an async build/test command. Parses output lines for errors.
/// Returns immediately; results accumulate in the returned TaskOutput.
/// Cancelling the output stops the command and everything it started.
pub fn run_async(cmd: &str, root: &Path, waker: Waker) -> Result<Arc<TaskOutput>, String> {
    let out = TaskOutput::new();
    let worker_out = out.clone();
    let cmd = cmd.to_string();
    let root = root.to_path_buf();
    thread::Builder::new()
        .name("build".to_string())
        .spawn(move || run_inner(&cmd, &root, &worker_out, &waker))
        .map_err(|e| format!("cannot start build thread: {e}"))?;
    Ok(out)
}

fn run_inner(cmd: &str, root: &Path, out: &Arc<TaskOutput>, waker: &Waker) {
    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg(cmd)
        .current_dir(root)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // Own process group, so stopping reaches the tools the shell started.
    #[cfg(unix)]
    command.process_group(0);
    match command.spawn() {
        Ok(mut child) => {
            let readers = spawn_readers(&mut child, root, out, waker);
            let exit = wait_or_stop(&mut child, out);
            if let Some(code) = exit {
                out.set_exit_code(code);
            }
            finish_readers(readers, out);
        }
        Err(e) => out.set_error(format!("Failed to spawn: {e}")),
    }
    out.mark_done();
    waker.wake();
}

/// Read stdout and stderr on their own threads.
fn spawn_readers(child: &mut Child, root: &Path, out: &Arc<TaskOutput>, waker: &Waker) -> Vec<JoinHandle<()>> {
    let streams: Vec<Box<dyn Read + Send>> = [
        child.stdout.take().map(|s| Box::new(s) as Box<dyn Read + Send>),
        child.stderr.take().map(|s| Box::new(s) as Box<dyn Read + Send>),
    ]
    .into_iter()
    .flatten()
    .collect();
    streams
        .into_iter()
        .filter_map(|stream| {
            let (root, out, waker) = (root.to_path_buf(), out.clone(), waker.clone());
            thread::Builder::new()
                .name("build-output".to_string())
                .spawn(move || read_lines(stream, &root, &out, &waker))
                .map_err(|e| log::warn!("build: cannot start output reader: {e}"))
                .ok()
        })
        .collect()
}

/// Wait for the build to exit; stop its process group once cancelled.
/// Returns the exit code (None when killed by a signal).
fn wait_or_stop(child: &mut Child, out: &TaskOutput) -> Option<i32> {
    let mut terminated_at: Option<Instant> = None;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.code(),
            Ok(None) => {}
            Err(e) => {
                log::warn!("build: waiting for process {}: {e}", child.id());
                return None;
            }
        }
        if out.is_cancelled() {
            match terminated_at {
                None => {
                    signal_group(child, Signal::Term);
                    terminated_at = Some(Instant::now());
                }
                Some(t) if t.elapsed() >= TERM_GRACE => signal_group(child, Signal::Kill),
                Some(_) => {}
            }
        }
        thread::sleep(POLL);
    }
}

/// After a normal exit, wait for the readers so all output is in. After a
/// stop, leave them: they end when the last process holding the pipes exits.
fn finish_readers(readers: Vec<JoinHandle<()>>, out: &TaskOutput) {
    if out.is_cancelled() {
        return;
    }
    for reader in readers {
        if reader.join().is_err() {
            log::warn!("build: output reader panicked");
        }
    }
}

fn read_lines<R: Read>(reader: R, root: &Path, state: &TaskOutput, waker: &Waker) {
    let reader = BufReader::new(reader);
    let mut batch: Vec<ResultEntry> = Vec::with_capacity(16);

    for line in reader.lines() {
        let Ok(line) = line else {
            break;
        };
        if let Some(entry) = crate::build_parse::parse_line(&line, root) {
            batch.push(entry);
        } else {
            // Include non-error lines as context (no file location)
            batch.push(ResultEntry {
                path: PathBuf::new(),
                line: 0,
                col: 0,
                text: line,
            });
        }
        if batch.len() >= 16 {
            state.push_entries(&mut batch);
            waker.wake();
        }
    }
    if !batch.is_empty() {
        state.push_entries(&mut batch);
        waker.wake();
    }
}

/// Resolve the build command for the workspace.
/// Priority: .kairn/init > auto-detect > None.
pub fn resolve_build_cmd(root: &Path) -> Option<String> {
    if let Some(cmd) = read_init_cmd(root, "build") {
        return Some(cmd);
    }
    crate::build_detect::detect(root).map(|bs| bs.build.to_string())
}

/// Resolve the test command for the workspace.
pub fn resolve_test_cmd(root: &Path) -> Option<String> {
    if let Some(cmd) = read_init_cmd(root, "test") {
        return Some(cmd);
    }
    crate::build_detect::detect(root).map(|bs| bs.test.to_string())
}

/// Resolve the test-file command, substituting {file}.
pub fn resolve_test_file_cmd(root: &Path, file: &str) -> Option<String> {
    if let Some(cmd) = read_init_cmd(root, "test-file") {
        return Some(cmd.replace("{file}", file));
    }
    crate::build_detect::detect(root)
        .and_then(|bs| bs.test_file)
        .map(|t| t.replace("{file}", file))
}

/// Resolve the test-at-cursor command, substituting {test_name}.
pub fn resolve_test_at_cursor_cmd(root: &Path, test_name: &str) -> Option<String> {
    if let Some(cmd) = read_init_cmd(root, "test-at-cursor") {
        return Some(cmd.replace("{test_name}", test_name));
    }
    // Fallback: cargo test for Rust, go test -run for Go
    if root.join("Cargo.toml").exists() {
        return Some(format!("cargo test {test_name}"));
    }
    if root.join("go.mod").exists() {
        return Some(format!("go test -run {test_name} ./..."));
    }
    None
}

/// Read a command from .kairn/init file.
fn read_init_cmd(root: &Path, key: &str) -> Option<String> {
    let init_path = root.join(".kairn").join("init");
    let content = std::fs::read_to_string(init_path).ok()?;
    for line in content.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix(key) {
            let rest = rest.trim_start();
            if let Some(cmd) = rest.strip_prefix('=') {
                return Some(cmd.trim().to_string());
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn resolve_build_from_cargo() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("Cargo.toml"), "").unwrap();
        assert_eq!(resolve_build_cmd(dir.path()), Some("cargo build".to_string()));
    }

    #[test]
    fn resolve_from_init_file() {
        let dir = TempDir::new().unwrap();
        std::fs::create_dir(dir.path().join(".kairn")).unwrap();
        std::fs::write(dir.path().join(".kairn/init"), "build = make -j8\ntest = make check\n").unwrap();
        assert_eq!(resolve_build_cmd(dir.path()), Some("make -j8".to_string()));
        assert_eq!(resolve_test_cmd(dir.path()), Some("make check".to_string()));
    }

    #[test]
    fn resolve_test_file_substitution() {
        let dir = TempDir::new().unwrap();
        std::fs::create_dir(dir.path().join(".kairn")).unwrap();
        std::fs::write(dir.path().join(".kairn/init"), "test-file = cargo test --lib {file}\n").unwrap();
        let cmd = resolve_test_file_cmd(dir.path(), "src/main.rs").unwrap();
        assert_eq!(cmd, "cargo test --lib src/main.rs");
    }

    #[test]
    fn resolve_none_when_no_markers() {
        let dir = TempDir::new().unwrap();
        assert!(resolve_build_cmd(dir.path()).is_none());
    }
}
