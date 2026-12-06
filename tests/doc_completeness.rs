// Marker for mcp-lint: #[cfg(test)]
//! The docs cover everything kairn has: every Tcl command it adds is in
//! the reference, the README and the LSP prelude; every hook event is in
//! the reference and the example config; every setting the code reads is
//! in the example config.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use kairn::scripting::hooks::HookEvent;

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// kairn's own Tcl commands: the engine's, less plain Tcl's.
fn kairn_commands() -> Vec<String> {
    let plain: BTreeSet<String> = rusticle::interpreter::Interpreter::new()
        .command_names()
        .into_iter()
        .collect();
    let mut engine = kairn::scripting::ScriptEngine::new(Some(kairn::mcp::permissions::new_permission_table()));
    engine.set_bindings(kairn::keymap::default_bindings());
    let names: BTreeSet<String> = engine
        .command_names()
        .into_iter()
        .filter(|n| !plain.contains(n))
        .collect();
    assert!(names.len() >= 10, "{names:?}");
    names.into_iter().collect()
}

#[test]
fn every_tcl_command_is_in_the_reference_and_the_readme() {
    let reference = read("doc/tcl-reference.md");
    let readme = read("README.md");
    for name in kairn_commands() {
        let code = format!("`{name}");
        assert!(reference.contains(&code), "doc/tcl-reference.md misses `{name}`");
        assert!(readme.contains(&code), "README.md misses `{name}`");
    }
}

#[test]
fn the_lsp_prelude_declares_every_tcl_command() {
    let prelude = read(".kairn/prelude.tcl");
    for name in kairn_commands() {
        let stub = format!("proc {name} ");
        assert!(prelude.contains(&stub), ".kairn/prelude.tcl misses `{stub}...`");
    }
}

#[test]
fn every_hook_event_is_documented() {
    let reference = read("doc/tcl-reference.md");
    let example = read("doc/example-init.tcl");
    for event in HookEvent::ALL.iter() {
        let name = event.as_str();
        assert!(
            reference.contains(name),
            "doc/tcl-reference.md misses hook event {name}"
        );
        assert!(example.contains(name), "doc/example-init.tcl misses hook event {name}");
    }
}

/// Every `.rs` file under `dir`.
fn sources(dir: &Path, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(fs::read_to_string(&path).unwrap_or_default());
        }
    }
}

/// The settings the code reads: `get_var("x")`, `extract_*(interp, "x"`,
/// the color table, and the key settings.
fn settings_read_by_code() -> BTreeSet<String> {
    let mut files = Vec::new();
    sources(Path::new("src"), &mut files);
    let readers = [
        r#"get_var\("([a-z][a-z0-9_.-]*)""#,
        r#"extract_[a-z_]+\(\s*[a-z_&]+,\s*"([a-z][a-z0-9_.-]*)""#,
        r#"\("(color\.[a-z_.]+)","#,
        r#"\("((?:keys|git)\.[a-z_]+)", "#,
    ];
    let mut found = BTreeSet::new();
    for pattern in readers {
        let re = regex::Regex::new(pattern).unwrap_or_else(|e| panic!("{pattern}: {e}"));
        for text in &files {
            found.extend(
                re.captures_iter(text)
                    .filter_map(|c| c.get(1))
                    .map(|m| m.as_str().to_string()),
            );
        }
    }
    found.retain(|name| !name.starts_with("keys.nosuch"));
    found
}

#[test]
fn every_setting_the_code_reads_is_in_the_example_config() {
    let example = read("doc/example-init.tcl");
    let settings = settings_read_by_code();
    assert!(settings.len() > 50, "the source scan found too little: {settings:?}");
    let missing: Vec<&String> = settings.iter().filter(|s| !example.contains(s.as_str())).collect();
    assert!(missing.is_empty(), "doc/example-init.tcl misses {missing:?}");
}
