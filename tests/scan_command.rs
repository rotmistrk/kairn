// Marker for mcp-lint: #[cfg(test)]
//! The Tcl `scan` command: rules land in the user layer at run time and in
//! the project layer while the project's `.kairn/init.tcl` loads; `:scan`
//! shows each line of the result in the message ring.

mod fixtures;
mod helpers;

use std::fs;

use fixtures::keys::colon;
use fixtures::session::open_session;
use helpers::TestHarness;
use kairn::scan::layer::Layer;
use kairn::scripting::ScriptEngine;

fn ring(h: &TestHarness) -> Vec<String> {
    h.state
        .messages()
        .lock()
        .map(|r| r.entries().iter().map(|m| m.text().to_string()).collect())
        .unwrap_or_default()
}

fn effective_origin(engine: &ScriptEngine, path: &str, option: &str) -> Option<Layer> {
    let state = engine.scan().lock().ok()?;
    state.config().effective(path).0.origin(option)
}

#[test]
fn runtime_rules_go_to_the_user_layer() {
    let mut engine = ScriptEngine::new(None);
    engine.eval("scan set /work/** -repos-depth 5 -poll off").unwrap();
    engine.eval("scan add * -ignore {@build tmp}").unwrap();
    let state = engine.scan().lock().unwrap();
    let (eff, errors) = state.config().effective("/work/app");
    assert!(errors.is_empty());
    assert_eq!((eff.repos_depth(), eff.poll()), (5, None));
    assert!(eff.is_ignored("dist") && eff.is_ignored("tmp") && eff.is_ignored("target"));
    assert_eq!(eff.origin("repos-depth"), Some(Layer::User));
}

#[test]
fn bad_input_is_an_error_and_changes_nothing() {
    let mut engine = ScriptEngine::new(None);
    let err = engine.eval("scan set * -repos-depth 4 -poll soon").unwrap_err();
    assert!(err.contains("not a duration"), "{err}");
    assert_ne!(effective_origin(&engine, "/w", "repos-depth"), Some(Layer::User));
    assert!(engine.eval("scan add * -ignore @nope").unwrap_err().contains("@nope"));
    assert!(engine.eval("scan set *").unwrap_err().starts_with("usage: scan"));
    assert!(engine.eval("scan frob").unwrap_err().starts_with("usage: scan"));
    assert!(engine
        .eval("scan reset * -colour")
        .unwrap_err()
        .contains("unknown option"));
}

#[test]
fn reset_drops_user_rules() {
    let mut engine = ScriptEngine::new(None);
    engine.eval("scan set * -repos-depth 9 -warn off").unwrap();
    assert_eq!(engine.eval("scan reset * -warn").unwrap(), "1 user rule(s) dropped");
    assert_eq!(effective_origin(&engine, "/w", "repos-depth"), Some(Layer::User));
    assert_eq!(engine.eval("scan reset *").unwrap(), "1 user rule(s) dropped");
    assert_eq!(effective_origin(&engine, "/w", "repos-depth"), None);
}

#[test]
fn project_init_rules_go_to_the_project_layer() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join(".kairn")).unwrap();
    let init = "scan set * -repos-depth 1\nscan del * -ignore target\n";
    fs::write(dir.path().join(".kairn/init.tcl"), init).unwrap();
    let mut engine = ScriptEngine::new(None);
    let warnings = engine.load_config(dir.path());
    assert!(warnings.iter().all(|w| !w.contains("init.tcl")), "{warnings:?}");
    let root = dir.path().canonicalize().unwrap();
    let root = root.to_string_lossy();
    assert_eq!(effective_origin(&engine, &root, "repos-depth"), Some(Layer::Project));
    let state = engine.scan().lock().unwrap();
    assert!(!state.config().effective(&root).0.is_ignored("target"));
    assert_eq!(state.layer(), Layer::User);
}

#[test]
fn show_and_groups() {
    let mut engine = ScriptEngine::new(None);
    let shown = engine.eval("scan show /").unwrap();
    assert!(shown.starts_with("scan settings for /:"), "{shown}");
    assert!(shown.contains("  repos-depth: 0 (built-in)") && shown.contains("  tree-depth: 1 (built-in)"));
    assert!(engine.eval("scan groups").unwrap().contains("@js: node_modules"));
}

#[test]
fn colon_scan_lists_lines_in_the_message_ring() {
    let mut s = open_session("a.md", "# hi\n", 100, 30);
    colon(&mut s.h, "scan show /");
    let all = ring(&s.h);
    assert!(all.iter().any(|m| m == "scan settings for /:"), "{all:?}");
    assert!(all.iter().any(|m| m == "  poll: off (built-in)"), "{all:?}");
    colon(&mut s.h, "scan set * -poll soon");
    assert!(ring(&s.h).iter().any(|m| m.contains("not a duration")));
}

#[test]
fn help_page_lists_commands_and_groups() {
    let page = kairn::help_topics::generate_topic("scan", &[]);
    assert!(
        page.contains("scan add PATTERN") && page.contains("  @rust: target"),
        "{page}"
    );
    assert!(kairn::help_topics::topic_names().contains(&"scan"));
}
