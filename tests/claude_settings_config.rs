// Marker for mcp-lint: #[cfg(test)]
//! `claude.cmd` and `claude.sop` in the config script.

use kairn::config::load_config_from;

fn load(script: &str) -> kairn::settings::AppSettings {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("init.tcl");
    std::fs::write(&path, script).unwrap();
    load_config_from(&path)
}

#[test]
fn defaults_run_claude_with_the_sop() {
    let s = load("");
    assert_eq!(s.claude().cmd(), ["claude"]);
    assert!(s.claude().sop());
}

#[test]
fn the_command_and_the_sop_can_be_set() {
    let s = load("set claude.cmd {/opt/bin/claude --model opus}\nset claude.sop off\n");
    assert_eq!(s.claude().cmd(), ["/opt/bin/claude", "--model", "opus"]);
    assert!(!s.claude().sop());
}

#[test]
fn bad_values_keep_the_defaults() {
    let s = load("set claude.cmd {}\nset claude.sop maybe\n");
    assert_eq!(s.claude().cmd(), ["claude"]);
    assert!(s.claude().sop());
}
