// Marker for mcp-lint: #[cfg(test)]
//! `doc/example-init.tcl` (the template of `--init-home`) with every
//! example turned on loads with no error: no setting, binding, hook or
//! command it shows is wrong.
//!
//! An example is a comment `# <command> ...` whose first word is a Tcl
//! command (plus the lines of a braced body it opens). Reference lines are
//! indented (`#   view zoom ;# ...`) and stay comments.

mod fixtures;
mod helpers;

use std::fs;

use fixtures::keymap::ring;
use helpers::TestHarness;
use kairn::scripting::ScriptEngine;
use txv_core::message::MsgLevel;

/// A probe for "is this word a command": the app's commands and config-only ones.
fn probe() -> ScriptEngine {
    let mut engine = ScriptEngine::new(None);
    engine.set_bindings(kairn::keymap::default_bindings());
    kairn::lsp::config_commands::register_lsp_commands(engine.interpreter_mut());
    engine
}

/// The template with every example uncommented.
fn all_examples_on(text: &str) -> (String, usize) {
    let probe = probe();
    let mut out = String::new();
    let (mut depth, mut examples) = (0i32, 0usize);
    for line in text.lines() {
        let code = line.strip_prefix("# ").filter(|code| {
            let word = code.split_whitespace().next().unwrap_or("");
            depth > 0 || (!code.starts_with(' ') && probe.has_command(word))
        });
        match code {
            Some(code) => {
                depth += braces(code);
                examples += 1;
                out.push_str(code);
            }
            None => out.push_str(line),
        }
        out.push('\n');
    }
    (out, examples)
}

fn braces(code: &str) -> i32 {
    code.chars().map(|c| i32::from(c == '{') - i32::from(c == '}')).sum()
}

#[test]
fn every_example_of_the_template_loads_without_errors() {
    let template = fs::read_to_string("doc/example-init.tcl").unwrap_or_else(|e| panic!("{e}"));
    let (config, examples) = all_examples_on(&template);
    assert!(examples > 100, "found the examples ({examples})");
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let path = dir.path().join("init.tcl");
    fs::write(&path, &config).unwrap_or_else(|e| panic!("{e}"));
    let h = TestHarness::with_config(dir.path(), 120, 30, &path);
    let errors: Vec<String> = h
        .state
        .messages()
        .lock()
        .map(|r| {
            r.entries()
                .iter()
                .filter(|m| matches!(m.level(), MsgLevel::Warn | MsgLevel::Error))
                .map(|m| m.text().to_string())
                .collect()
        })
        .unwrap_or_default();
    assert!(errors.is_empty(), "{errors:#?}\nall messages: {:#?}", ring(&h));
}
