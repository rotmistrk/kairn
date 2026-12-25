// Marker for mcp-lint: #[cfg(test)]
//! `kiro.context on`: with each prompt kairn tells Kiro which file and line the
//! user is at, through the prompt hook's output.

mod helpers;

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixListener;
use std::process::{Command, Stdio};
use std::thread;

use helpers::{temp_project, TestHarness};
use kairn::commands::{OpenFileRequest, CM_OPEN_FILE_FOCUS};
use kairn::mcp::commands::{McpAction, McpCommandQueue};
use serde_json::Value;
use txv_core::run::Waker;
use txv_widgets::TabLabel;

const HOOK_JSON: &str = r#"{"session_id":"sess_c","hook_event_name":"UserPromptSubmit","cwd":"/p"}"#;

/// `kairn --report-event` against a socket that answers `reply`; its stdout.
fn hook_output(reply: &str) -> String {
    let dir = temp_project(&[("a.txt", "")]);
    let socket = dir.path().join("k.sock");
    let listener = UnixListener::bind(&socket).unwrap_or_else(|e| panic!("bind: {e}"));
    let reply = reply.to_string();
    let server = thread::spawn(move || {
        let (stream, _) = listener.accept().ok()?;
        let mut line = String::new();
        BufReader::new(stream.try_clone().ok()?).read_line(&mut line).ok()?;
        let mut stream = stream;
        writeln!(stream, "{reply}").ok()
    });
    let mut child = Command::new(env!("CARGO_BIN_EXE_kairn"))
        .arg("--report-event")
        .env("KAIRN_TAB", "t1")
        .env("KAIRN_MCP_SOCKET", &socket)
        .env("XDG_RUNTIME_DIR", std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|e| panic!("spawn: {e}"));
    if let Some(mut input) = child.stdin.take() {
        let _ = input.write_all(HOOK_JSON.as_bytes());
    }
    let mut out = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        let _ = stdout.read_to_string(&mut out);
    }
    let status = child.wait().unwrap_or_else(|e| panic!("wait: {e}"));
    assert_eq!(status.code(), Some(0));
    let _ = server.join();
    out
}

#[test]
fn the_hook_prints_the_context_kairn_sends() {
    let out =
        hook_output(r#"{"jsonrpc":"2.0","id":1,"result":{"ok":true,"context":"[kairn] The user has a.rs open."}}"#);
    assert_eq!(out, "[kairn] The user has a.rs open.\n");
}

#[test]
fn without_context_the_hook_prints_nothing() {
    assert_eq!(hook_output(r#"{"jsonrpc":"2.0","id":1,"result":{"ok":true}}"#), "");
    assert_eq!(hook_output("not json"), "");
}

fn event(h: &mut TestHarness, tab: &str, name: &str) -> Value {
    h.exec_mcp(McpAction::AgentEvent {
        tab: tab.to_string(),
        session_id: "sess_c".to_string(),
        event: name.to_string(),
        detail: String::new(),
    })
    .unwrap_or_else(|e| panic!("{e}"))
}

fn harness_with_file(context: bool) -> (tempfile::TempDir, TestHarness, String) {
    let dir = temp_project(&[("src/main.rs", "fn main() {}\n")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));
    h.state.settings_mut().kiro_mut().set_context(context);
    let path = h.state.root_dir().join("src/main.rs");
    h.dispatch_command(CM_OPEN_FILE_FOCUS, Some(Box::new(OpenFileRequest::new(path))));
    h.run_cycles(3);
    let tab = h.state.kiro_registry_mut().register(&TabLabel::named("Kiro", "review"));
    (dir, h, tab)
}

#[test]
fn a_prompt_gets_the_active_file_and_line() {
    let (_dir, mut h, tab) = harness_with_file(true);
    let reply = event(&mut h, &tab, "UserPromptSubmit");
    let context = reply["context"].as_str().unwrap_or_default();
    assert!(
        context.starts_with("[kairn] The user has src/main.rs open (line 1, col 1"),
        "{reply}"
    );
}

#[test]
fn no_context_when_off_or_for_other_events() {
    let (_dir, mut h, tab) = harness_with_file(false);
    assert!(event(&mut h, &tab, "UserPromptSubmit").get("context").is_none());
    h.state.settings_mut().kiro_mut().set_context(true);
    assert!(event(&mut h, &tab, "Stop").get("context").is_none());
}
