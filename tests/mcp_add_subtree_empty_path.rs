//! Test: MCP add_subtree with empty path adds items at top level.

mod helpers;

use helpers::TestHarness;
use kairn::mcp::commands::{McpAction, McpCommandQueue};
use serde_json::json;
use txv_core::run::Waker;

fn temp_project_with_todo(items: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let mut todo = duir_core::TodoFile::new("Todo");
    todo.items = items.iter().map(|t| duir_core::TodoItem::new(*t)).collect();
    let content = serde_json::to_string_pretty(&todo).unwrap();
    std::fs::write(dir.path().join(".kairn.todo"), content).unwrap();
    dir
}

fn read_todo(dir: &std::path::Path) -> duir_core::TodoFile {
    let content = std::fs::read_to_string(dir.join(".kairn.todo")).unwrap();
    serde_json::from_str(&content).unwrap()
}

#[test]
fn add_subtree_empty_path_adds_top_level_items() {
    let dir = temp_project_with_todo(&["existing"]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));

    let items = vec![
        json!({"title": "new-top-1"}),
        json!({"title": "new-top-2", "items": [{"title": "child-a"}]}),
    ];
    let result = h.exec_mcp(McpAction::TodoAddSubtree { path: vec![], items });
    assert!(result.is_ok(), "add_subtree with empty path failed: {result:?}");

    let todo = read_todo(dir.path());
    assert_eq!(todo.items.len(), 3, "should have 3 top-level items");
    assert_eq!(todo.items[0].title, "existing");
    assert_eq!(todo.items[1].title, "new-top-1");
    assert_eq!(todo.items[2].title, "new-top-2");
    assert_eq!(todo.items[2].items.len(), 1);
    assert_eq!(todo.items[2].items[0].title, "child-a");
}
