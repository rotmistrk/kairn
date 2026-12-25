// Marker for mcp-lint: #[cfg(test)]
//! A Kiro hook tells kairn the session id of its tab: through the real
//! `kairn --report-event` command, the `kairn/agent_event` method, and the
//! saved state. The hook must never disturb Kiro: always exit 0, print nothing.

mod helpers;

use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixListener;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use helpers::{temp_project, TestHarness};
use kairn::mcp::commands::{McpAction, McpCommandQueue};
use kairn::mcp::server::McpServer;
use kairn::mcp::snapshot::McpSnapshot;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use txv_core::run::Waker;
use txv_widgets::TabLabel;

const HOOK_JSON: &str = r#"{"session_id":"sess_abc","hook_event_name":"UserPromptSubmit","cwd":"/p","prompt":"hi"}"#;

/// Run `kairn --report-event` with `stdin`; returns (exit code, stdout, elapsed).
fn report(envs: &[(&str, &str)], stdin: &str) -> (i32, String, Duration) {
    let started = Instant::now();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_kairn"));
    cmd.arg("--report-event")
        .env_remove("KAIRN_TAB")
        .env_remove("KAIRN_MCP_SOCKET")
        .env("XDG_RUNTIME_DIR", std::env::temp_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let mut child = cmd.spawn().unwrap_or_else(|e| panic!("spawn kairn: {e}"));
    if let Some(mut input) = child.stdin.take() {
        let _ = input.write_all(stdin.as_bytes());
    }
    let mut out = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        let _ = stdout.read_to_string(&mut out);
    }
    let status = child.wait().unwrap_or_else(|e| panic!("wait: {e}"));
    (status.code().unwrap_or(-1), out, started.elapsed())
}

/// A socket that answers one request: returns the request line it received.
fn fake_kairn(dir: &Path) -> (String, thread::JoinHandle<Option<String>>) {
    let path = dir.join("fake.sock").to_string_lossy().into_owned();
    let listener = UnixListener::bind(&path).unwrap_or_else(|e| panic!("bind: {e}"));
    let handle = thread::spawn(move || {
        let (stream, _) = listener.accept().ok()?;
        let mut line = String::new();
        BufReader::new(stream.try_clone().ok()?).read_line(&mut line).ok()?;
        let mut stream = stream;
        let _ = writeln!(stream, r#"{{"jsonrpc":"2.0","id":1,"result":{{"ok":true}}}}"#);
        Some(line)
    });
    (path, handle)
}

#[test]
fn the_hook_command_sends_tab_session_and_event() {
    let dir = temp_project(&[("a.txt", "")]);
    let (socket, server) = fake_kairn(dir.path());
    let (code, out, _) = report(&[("KAIRN_TAB", "tab-1"), ("KAIRN_MCP_SOCKET", &socket)], HOOK_JSON);
    assert_eq!(code, 0);
    assert_eq!(out, "", "stdout goes to the model: it must stay empty");
    let line = server.join().ok().flatten().unwrap_or_default();
    let req: Value = serde_json::from_str(&line).unwrap_or_else(|e| panic!("{e}: {line:?}"));
    assert_eq!(req["method"], "kairn/agent_event");
    assert_eq!(req["params"]["tab"], "tab-1");
    assert_eq!(req["params"]["session_id"], "sess_abc");
    assert_eq!(req["params"]["event"], "UserPromptSubmit");
}

#[test]
fn outside_kairn_the_hook_does_nothing() {
    let dir = temp_project(&[("a.txt", "")]);
    let (socket, server) = fake_kairn(dir.path());
    let (code, out, _) = report(&[("KAIRN_MCP_SOCKET", &socket)], HOOK_JSON);
    assert_eq!((code, out.as_str()), (0, ""));
    drop(server); // never contacted: the listener thread stays blocked, the test ends anyway
}

#[test]
fn an_unreachable_kairn_does_not_hurt_kiro() {
    let (code, out, took) = report(
        &[("KAIRN_TAB", "tab-1"), ("KAIRN_MCP_SOCKET", "/nonexistent/kairn.sock")],
        HOOK_JSON,
    );
    assert_eq!((code, out.as_str()), (0, ""));
    assert!(took < Duration::from_secs(5), "took {took:?}");
}

#[test]
fn bad_hook_input_is_ignored() {
    let dir = temp_project(&[("a.txt", "")]);
    let (socket, _server) = fake_kairn(dir.path());
    for input in ["", "not json", r#"{"hook_event_name":"Stop"}"#] {
        let (code, out, _) = report(&[("KAIRN_TAB", "t"), ("KAIRN_MCP_SOCKET", &socket)], input);
        assert_eq!((code, out.as_str()), (0, ""), "input {input:?}");
    }
}

fn server_without_queue() -> McpServer {
    McpServer::new(Arc::new(Mutex::new(McpSnapshot::default())), None, None)
}

fn ask(server: &McpServer, request: Value) -> Value {
    let mut out = Vec::new();
    server
        .run(format!("{request}\n").as_bytes(), &mut out)
        .unwrap_or_else(|e| panic!("run: {e}"));
    serde_json::from_slice(&out).unwrap_or_else(|e| panic!("{e}: {:?}", String::from_utf8_lossy(&out)))
}

#[test]
fn the_method_needs_a_tab_and_a_session() {
    let server = server_without_queue();
    let reply = ask(
        &server,
        json!({"jsonrpc":"2.0","id":7,"method":"kairn/agent_event","params":{"tab":"t"}}),
    );
    assert_eq!(reply["error"]["code"], -32602);
    assert_eq!(reply["id"], 7);
}

#[test]
fn the_method_is_not_an_mcp_tool() {
    let server = server_without_queue();
    let reply = ask(&server, json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}));
    let names = reply["result"]["tools"].to_string();
    assert!(!names.contains("agent_event"), "the model must not see it");
}

#[test]
fn the_session_id_reaches_the_tab_and_the_state_file() {
    let dir = temp_project(&[("a.txt", "")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));
    let tab = h.state.kiro_registry_mut().register(&TabLabel::named("Kiro", "review"));
    let action = |session: &str| McpAction::AgentEvent {
        tab: tab.clone(),
        session_id: session.to_string(),
        event: "UserPromptSubmit".to_string(),
        detail: String::new(),
    };
    let reply = h.exec_mcp(action("sess_1")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(reply["changed"], true);
    assert_eq!(h.state.kiro_registry().session_of(&tab), Some("sess_1"));
    let saved = std::fs::read_to_string(dir.path().join(".kairn.state")).unwrap_or_default();
    let state: Value = serde_json::from_str(&saved).unwrap_or_default();
    assert_eq!(
        state["kiro_tabs"]["review"]["session_id"], "sess_1",
        "state file:\n{saved}"
    );
    let again = h.exec_mcp(action("sess_1")).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(again["changed"], false, "the same session twice changes nothing");
}

#[test]
fn an_unknown_tab_is_answered_not_fatal() {
    let dir = temp_project(&[("a.txt", "")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));
    let reply = h
        .exec_mcp(McpAction::AgentEvent {
            tab: "gone".into(),
            session_id: "sess_x".into(),
            event: "UserPromptSubmit".into(),
            detail: String::new(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(reply["known"], false);
    assert_eq!(reply["changed"], false);
}

#[test]
fn the_kairn_agent_file_carries_the_session_hook_once() {
    let dir = temp_project(&[("a.txt", "")]);
    kairn::mcp::agent_file::write_agent_file(dir.path());
    kairn::mcp::agent_file::write_agent_file(dir.path());
    let text = std::fs::read_to_string(dir.path().join(".kiro/agents/kairn.json")).unwrap_or_default();
    let agent: Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{e}: {text}"));
    let hooks = agent["hooks"].as_array().cloned().unwrap_or_default();
    assert_eq!(hooks.len(), 1, "hooks: {hooks:?}");
    assert_eq!(hooks[0]["trigger"], "UserPromptSubmit");
    let command = hooks[0]["action"]["command"].as_str().unwrap_or_default();
    assert!(
        command.contains("--report-event") && command.ends_with("exit 0"),
        "{command}"
    );
    assert!(command.contains("KAIRN_TAB"), "no-op outside kairn: {command}");
}

#[test]
fn a_current_agent_file_that_kiro_upgraded_is_left_alone() {
    let dir = temp_project(&[("a.txt", "")]);
    let path = dir.path().join(".kiro/agents/kairn.json");
    kairn::mcp::agent_file::write_agent_file(dir.path());
    // Kiro rewrites the file on startup: it adds its own fields.
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let mut agent: Value = serde_json::from_str(&text).unwrap_or_default();
    agent["kiroUpgrade"] = json!({"revision": 5});
    agent["permissions"] = json!({"rules": []});
    std::fs::write(&path, agent.to_string()).unwrap_or_else(|e| panic!("{e}"));
    kairn::mcp::agent_file::write_agent_file(dir.path());
    let again: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_default()).unwrap_or_default();
    assert_eq!(
        again["kiroUpgrade"]["revision"], 5,
        "kept: kairn did not rewrite a current file"
    );
}

#[test]
fn an_outdated_agent_file_is_rewritten() {
    let dir = temp_project(&[("a.txt", "")]);
    let path = dir.path().join(".kiro/agents/kairn.json");
    std::fs::create_dir_all(dir.path().join(".kiro/agents")).unwrap_or_else(|e| panic!("{e}"));
    let old =
        r#"{"name":"kairn","mcpServers":{"kairn":{"command":"/old/kairn","args":["--mcp-connect"]}},"kiroUpgrade":{}}"#;
    std::fs::write(&path, old).unwrap_or_else(|e| panic!("{e}"));
    kairn::mcp::agent_file::write_agent_file(dir.path());
    let agent: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap_or_default()).unwrap_or_default();
    assert_ne!(agent["mcpServers"]["kairn"]["command"], "/old/kairn");
    assert!(agent["hooks"].to_string().contains("--report-event"));
}
