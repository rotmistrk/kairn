//! Integration tests for MCP Tier 2 — file/tab management tools.

mod helpers;

use helpers::{temp_project, TestHarness};
use std::sync::{Arc, Mutex};

use kairn::mcp::commands::{McpAction, McpCommandQueue};
use kairn::mcp::snapshot::McpSnapshot;
use txv_core::run::Waker;

#[test]
fn refresh_request_shows_a_tab_opened_since_the_last_refresh() {
    let dir = temp_project(&[
        ("src/lib.rs", "pub mod parser;\npub mod render;\n"),
        (
            "src/parser.rs",
            "pub fn parse(input: &str) -> Vec<&str> {\n    input.split(',').collect()\n}\n",
        ),
    ]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));
    let snap = Arc::new(Mutex::new(McpSnapshot::default()));
    h.state.set_mcp_snapshot(Arc::clone(&snap));
    let has_tab = |name: &str| {
        snap.lock()
            .map(|s| s.tabs().iter().any(|t| t.name().contains(name)))
            .unwrap_or(false)
    };

    h.exec_mcp(McpAction::OpenFile {
        path: "src/lib.rs".to_string(),
    })
    .unwrap_or_else(|e| panic!("open lib.rs: {e}"));
    h.exec_mcp(McpAction::RefreshSnapshot)
        .unwrap_or_else(|e| panic!("refresh: {e}"));
    assert!(has_tab("lib.rs"));

    // The periodic refresh just ran; only the request makes parser.rs visible now.
    h.exec_mcp(McpAction::OpenFile {
        path: "src/parser.rs".to_string(),
    })
    .unwrap_or_else(|e| panic!("open parser.rs: {e}"));
    h.exec_mcp(McpAction::RefreshSnapshot)
        .unwrap_or_else(|e| panic!("refresh: {e}"));
    assert!(has_tab("parser.rs"), "refreshed on request, not on a timer");
}

#[test]
fn mcp_open_file_creates_tab() {
    let dir = temp_project(&[("src/lib.rs", "pub fn hello() {}\n")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    let result = h.exec_mcp(McpAction::OpenFile {
        path: "src/lib.rs".to_string(),
    });
    assert!(result.is_ok(), "open_file should succeed: {result:?}");

    // A read tool asks for a fresh snapshot first; do the same through the queue.
    let snap = Arc::new(Mutex::new(McpSnapshot::default()));
    h.state.set_mcp_snapshot(Arc::clone(&snap));
    let refreshed = h.exec_mcp(McpAction::RefreshSnapshot);
    assert!(refreshed.is_ok(), "refresh should succeed: {refreshed:?}");
    let locked = snap.lock().unwrap();
    let has_tab = locked.tabs().iter().any(|t| t.name().contains("lib.rs"));
    assert!(has_tab, "Expected lib.rs tab in snapshot");
}

#[test]
fn mcp_create_file_writes_and_opens() {
    let dir = temp_project(&[("dummy.txt", "")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    let result = h.exec_mcp(McpAction::CreateFile {
        path: "new/file.txt".to_string(),
        content: "hello world".to_string(),
    });
    assert!(result.is_ok(), "create_file should succeed: {result:?}");

    // Verify file on disk
    let path = dir.path().join("new/file.txt");
    assert!(path.exists(), "File should exist on disk");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "hello world");
}

#[test]
fn mcp_close_tab_removes_tab() {
    let dir = temp_project(&[("a.txt", "aaa\n")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    // First open the file via MCP
    let result = h.exec_mcp(McpAction::OpenFile {
        path: "a.txt".to_string(),
    });
    assert!(result.is_ok());

    // Now close it via MCP
    let result = h.exec_mcp(McpAction::CloseTab {
        name: "a.txt".to_string(),
    });
    assert!(result.is_ok(), "close_tab should succeed: {result:?}");
}

#[test]
fn mcp_open_file_not_found_returns_error() {
    let dir = temp_project(&[("dummy.txt", "")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    let result = h.exec_mcp(McpAction::OpenFile {
        path: "nonexistent.rs".to_string(),
    });
    assert!(result.is_err(), "open_file should fail for missing file");
    assert!(result.unwrap_err().contains("not found"));
}

#[test]
fn mcp_edit_buffer_replaces_lines() {
    let dir = temp_project(&[("a.txt", "line1\nline2\nline3\n")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    // Open the file
    h.exec_mcp(McpAction::OpenFile {
        path: "a.txt".to_string(),
    })
    .unwrap();

    // Replace line 1 (0-indexed)
    let result = h.exec_mcp(McpAction::EditBuffer {
        name: "a.txt".to_string(),
        start_line: 1,
        end_line: 2,
        text: "replaced\n".to_string(),
    });
    assert!(result.is_ok(), "edit_buffer failed: {result:?}");

    // Save and verify
    h.exec_mcp(McpAction::SaveFile {
        name: "a.txt".to_string(),
    })
    .unwrap();
    let content = std::fs::read_to_string(dir.path().join("a.txt")).unwrap();
    assert_eq!(content, "line1\nreplaced\nline3\n");
}

#[test]
fn mcp_insert_text_at_position() {
    let dir = temp_project(&[("b.txt", "hello world\n")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    h.exec_mcp(McpAction::OpenFile {
        path: "b.txt".to_string(),
    })
    .unwrap();

    let result = h.exec_mcp(McpAction::InsertText {
        name: "b.txt".to_string(),
        line: 0,
        col: 5,
        text: " beautiful".to_string(),
    });
    assert!(result.is_ok(), "insert_text failed: {result:?}");

    h.exec_mcp(McpAction::SaveFile {
        name: "b.txt".to_string(),
    })
    .unwrap();
    let content = std::fs::read_to_string(dir.path().join("b.txt")).unwrap();
    assert_eq!(content, "hello beautiful world\n");
}

#[test]
fn mcp_set_cursor_moves_position() {
    let dir = temp_project(&[("c.txt", "aaa\nbbb\nccc\n")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    h.exec_mcp(McpAction::OpenFile {
        path: "c.txt".to_string(),
    })
    .unwrap();

    let result = h.exec_mcp(McpAction::SetCursor {
        name: "c.txt".to_string(),
        line: 2,
        col: 1,
    });
    assert!(result.is_ok(), "set_cursor failed: {result:?}");
}

#[test]
fn mcp_save_file_persists() {
    let dir = temp_project(&[("d.txt", "original\n")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    h.exec_mcp(McpAction::OpenFile {
        path: "d.txt".to_string(),
    })
    .unwrap();
    h.exec_mcp(McpAction::InsertText {
        name: "d.txt".to_string(),
        line: 0,
        col: 0,
        text: "prefix ".to_string(),
    })
    .unwrap();
    h.exec_mcp(McpAction::SaveFile {
        name: "d.txt".to_string(),
    })
    .unwrap();

    let content = std::fs::read_to_string(dir.path().join("d.txt")).unwrap();
    assert_eq!(content, "prefix original\n");
}
