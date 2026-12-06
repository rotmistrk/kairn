// Marker for mcp-lint: #[cfg(test)]
//! Every documented `keymap` and `statusbar` example runs: each Tcl block
//! of the docs that uses them is evaluated against the default bindings,
//! with no error.

use std::fs;

use kairn::scripting::ScriptEngine;

/// The ```tcl blocks of `text` that use `keymap` or `statusbar`.
fn keymap_blocks(text: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        match (&mut current, line.trim_start()) {
            (None, l) if l.starts_with("```tcl") => current = Some(String::new()),
            (Some(block), l) if l.starts_with("```") => {
                if block.contains("keymap ") || block.contains("statusbar ") {
                    blocks.push(block.clone());
                }
                current = None;
            }
            (Some(block), _) => {
                block.push_str(line);
                block.push('\n');
            }
            (None, _) => {}
        }
    }
    blocks
}

fn engine() -> ScriptEngine {
    txv_widgets::tiled_workspace::register_commands();
    kairn::commands::register_commands();
    let mut engine = ScriptEngine::new(None);
    engine.set_bindings(kairn::keymap::default_bindings());
    engine
}

fn check(doc: &str) {
    let text = fs::read_to_string(doc).unwrap_or_else(|e| panic!("{doc}: {e}"));
    let blocks = keymap_blocks(&text);
    assert!(!blocks.is_empty(), "{doc} has keymap examples");
    for block in blocks {
        let mut engine = engine();
        if let Err(e) = engine.eval(&block) {
            panic!("{doc}: example fails: {e}\n{block}");
        }
    }
}

#[test]
fn the_tcl_reference_keymap_examples_run() {
    check("doc/tcl-reference.md");
}

#[test]
fn the_readme_keymap_examples_run() {
    check("README.md");
}
