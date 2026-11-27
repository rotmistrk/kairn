//! A build belongs to its results tab, like a grep: output lands in that tab
//! whichever tab is active, closing the tab or re-running stops the build and
//! every process it started, Ctrl-C stops it, and next-error / MCP read the
//! errors from that tab.

mod fixtures;
mod helpers;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use fixtures::tabs::desktop;
use helpers::TestHarness;
use kairn::mcp::commands::{McpAction, McpCommandQueue, McpRequest};
use kairn::slots::SlotId;
use kairn::task_progress::TaskState;
use kairn::views::results::ResultsView;
use txv_core::event::{KeyCode, KeyMod};
use txv_core::run::Waker;

fn temp_root() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    (dir, root)
}

fn write(root: &Path, rel: &str, content: &str) {
    let full = root.join(rel);
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir: {e}"));
    }
    std::fs::write(full, content).unwrap_or_else(|e| panic!("write {rel}: {e}"));
}

fn key(h: &mut TestHarness, code: KeyCode, mods: KeyMod) {
    h.inject_key(code, mods);
    h.run_cycles(2);
}

fn mx(h: &mut TestHarness, cmd: &str) {
    key(h, KeyCode::Char('x'), KeyMod::ALT);
    h.inject_str(cmd);
    key(h, KeyCode::Enter, KeyMod::default());
}

fn wait_until(h: &mut TestHarness, what: &str, mut done: impl FnMut(&mut TestHarness) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !done(h) {
        assert!(Instant::now() < deadline, "timed out: {what}\n{}", h.screen_text());
        std::thread::sleep(Duration::from_millis(10));
        h.run_cycles(1);
    }
}

/// Project with a build command defined in Tcl (as `.kairn/init` would).
fn project(build_script: &str) -> (tempfile::TempDir, PathBuf, TestHarness) {
    let (dir, root) = temp_root();
    write(
        &root,
        "src/main.rs",
        "fn main() {\n    let total = compute();\n    println!(\"{total}\");\n}\n",
    );
    write(&root, "build.sh", build_script);
    let mut h = TestHarness::with_size(&root, 120, 40);
    h.run_cycles(2);
    h.state
        .script_mut()
        .eval("proc build-command {} { return {sh build.sh} }")
        .unwrap_or_else(|e| panic!("tcl: {e}"));
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));
    (dir, root, h)
}

fn results_view<'a>(h: &'a mut TestHarness, title: &str) -> Option<&'a ResultsView> {
    let panel = desktop(h).panel_mut(SlotId::Tools as usize)?;
    let idx = (0..panel.tab_count()).find(|&i| panel.tab_title(i) == Some(title))?;
    panel.view_at_mut(idx)?.as_any_mut()?.downcast_ref::<ResultsView>()
}

/// Text of the tools tab titled `title`, if it is a results view.
fn results_text(h: &mut TestHarness, title: &str) -> Option<Vec<String>> {
    let rv = results_view(h, title)?;
    Some(rv.entries().iter().map(|e| e.text().to_string()).collect())
}

/// Whether the build in the tab titled `title` has finished on its own.
fn finished(h: &mut TestHarness, title: &str) -> bool {
    results_view(h, title)
        .and_then(ResultsView::task_status)
        .is_some_and(|(p, _)| p.state() == TaskState::Done)
}

fn read_pid(root: &Path, h: &mut TestHarness) -> libc::pid_t {
    let file = root.join("sleep.pid");
    wait_until(h, "build wrote its child's pid", |_| {
        std::fs::read_to_string(&file).is_ok_and(|s| s.trim().parse::<i32>().is_ok())
    });
    let text = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("pid file: {e}"));
    text.trim().parse().unwrap_or_else(|e| panic!("pid {text:?}: {e}"))
}

fn process_gone(pid: libc::pid_t) -> bool {
    // SAFETY: kill(2) with signal 0 only checks whether the process exists.
    unsafe { libc::kill(pid, 0) != 0 }
}

/// A build whose compiler step (a child of the shell) runs for a minute.
const LONG_BUILD: &str = "echo 'Compiling kairn v0.1.0'\nsleep 60 &\necho $! > sleep.pid\nwait\n";

const FAILING_BUILD: &str = "\
echo '   Compiling kairn v0.1.0'
sleep 0.3
echo 'error[E0425]: cannot find function `compute` in this scope'
echo ' --> src/main.rs:2:17'
echo 'src/main.rs:2:17: error: cannot find function compute'
echo 'src/main.rs:3:5: warning: unused variable'
exit 101
";

#[test]
fn build_output_reaches_its_own_tab_when_another_is_active() {
    let (_dir, _root, mut h) = project(FAILING_BUILD);
    mx(&mut h, "build");
    // Before the build prints anything, a search tab becomes the active tools tab.
    mx(&mut h, "grep println");
    wait_until(&mut h, "build finished", |h| finished(h, "Build"));
    h.run_cycles(2);
    let build = results_text(&mut h, "Build").unwrap_or_else(|| panic!("Build tab exists"));
    assert!(
        build.iter().any(|t| t.contains("cannot find function compute")),
        "{build:?}"
    );
    let grep = results_text(&mut h, "grep:println").unwrap_or_else(|| panic!("grep tab exists"));
    assert!(
        grep.iter().all(|t| !t.contains("Compiling")),
        "build output leaked into grep: {grep:?}"
    );
}

#[test]
fn closing_the_build_tab_stops_everything_it_started() {
    let (_dir, root, mut h) = project(LONG_BUILD);
    mx(&mut h, "build");
    let pid = read_pid(&root, &mut h);
    assert!(!process_gone(pid), "compiler step is running");
    key(&mut h, KeyCode::Char('q'), KeyMod::default());
    wait_until(&mut h, "child of the build stopped", |_| process_gone(pid));
}

#[test]
fn rerunning_the_build_stops_the_previous_run() {
    let (_dir, root, mut h) = project(LONG_BUILD);
    mx(&mut h, "build");
    let first = read_pid(&root, &mut h);
    std::fs::remove_file(root.join("sleep.pid")).unwrap_or_else(|e| panic!("rm: {e}"));
    mx(&mut h, "build");
    let second = read_pid(&root, &mut h);
    wait_until(&mut h, "first run stopped", |_| process_gone(first));
    assert!(!process_gone(second), "the new run keeps going");
    key(&mut h, KeyCode::Char('q'), KeyMod::default());
    wait_until(&mut h, "second run stopped", |_| process_gone(second));
}

#[test]
fn ctrl_c_stops_the_build() {
    let (_dir, root, mut h) = project(LONG_BUILD);
    mx(&mut h, "build");
    let pid = read_pid(&root, &mut h);
    key(&mut h, KeyCode::Char('c'), KeyMod::CTRL);
    wait_until(&mut h, "build stopped", |h| h.contains("Stopped:"));
    wait_until(&mut h, "child stopped", |_| process_gone(pid));
}

fn exec_mcp(h: &mut TestHarness, action: McpAction) -> serde_json::Value {
    let queue = h.state.mcp_commands().as_ref().unwrap_or_else(|| panic!("mcp queue"));
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    if let Ok(mut q) = queue.queue_handle().lock() {
        q.push_back(McpRequest::new(action, tx));
    }
    h.dispatch_command(kairn::commands::CM_CURSOR_MOVED, Some(Box::new((0u32, 0u32))));
    rx.recv()
        .unwrap_or_else(|e| panic!("mcp reply: {e}"))
        .unwrap_or_else(|e| panic!("mcp: {e}"))
}

#[test]
fn next_error_starts_at_the_first_error_and_mcp_lists_them() {
    let (_dir, _root, mut h) = project(FAILING_BUILD);
    mx(&mut h, "build");
    wait_until(&mut h, "build finished", |h| h.contains("Exit 101"));
    let errors = exec_mcp(&mut h, McpAction::GetBuildErrors);
    let lines: Vec<u64> = errors["errors"]
        .as_array()
        .map(|a| a.iter().filter_map(|e| e["line"].as_u64()).collect())
        .unwrap_or_default();
    assert!(lines.contains(&2) && lines.contains(&3), "{errors}");
    assert_eq!(errors["errors"][0]["file"], "src/main.rs");

    // The editor's cursor position (line,col) lands on the first error, not the second.
    let first = &errors["errors"][0];
    let position = format!("{},{}", first["line"], first["col"]);
    mx(&mut h, "next-error");
    h.run_cycles(3);
    assert!(
        h.contains(&position),
        "cursor at the first error ({position}):\n{}",
        h.screen_text()
    );

    key(&mut h, KeyCode::F(4), KeyMod::default());
    key(&mut h, KeyCode::Char('q'), KeyMod::default());
    let after = exec_mcp(&mut h, McpAction::GetBuildErrors);
    assert_eq!(
        after["errors"].as_array().map(Vec::len),
        Some(0),
        "closed tab, no error list: {after}"
    );
}
