// Marker for mcp-lint: #[cfg(test)]
use super::*;

#[test]
fn every_event_runs_the_report_hook_and_always_exits_zero() {
    let settings = settings_json("/opt/my kairn/kairn");
    for event in HOOK_EVENTS {
        let command = settings["hooks"][event][0]["hooks"][0]["command"]
            .as_str()
            .unwrap_or("");
        assert!(
            command.contains("'/opt/my kairn/kairn' --report-event"),
            "{event}: {command}"
        );
        assert!(command.starts_with("[ -z \"$KAIRN_TAB\" ] ||"), "{command}");
        assert!(command.ends_with("exit 0"), "{command}");
    }
}

#[test]
fn the_mcp_entry_connects_through_the_bridge() {
    let mcp = mcp_json("/bin/kairn");
    assert_eq!(mcp["mcpServers"]["kairn"]["command"], "/bin/kairn");
    assert_eq!(mcp["mcpServers"]["kairn"]["args"], json!(["--mcp-connect"]));
}

#[test]
fn the_launch_files_are_written_and_named_in_the_arguments() {
    let dir = tempfile::tempdir().unwrap();
    let args = write_launch_files(dir.path(), "/bin/kairn", true).unwrap();
    let flags: Vec<&str> = args.iter().step_by(2).map(String::as_str).collect();
    assert_eq!(flags, ["--settings", "--mcp-config", "--append-system-prompt-file"]);
    for path in args.iter().skip(1).step_by(2) {
        assert!(fs::metadata(path).is_ok_and(|m| m.len() > 0), "{path}");
    }
    let settings: Value = serde_json::from_str(&fs::read_to_string(&args[1]).unwrap()).unwrap();
    assert!(settings["hooks"]["Stop"].is_array());
}

#[test]
fn the_sop_can_be_left_out() {
    let dir = tempfile::tempdir().unwrap();
    let args = write_launch_files(dir.path(), "/bin/kairn", false).unwrap();
    assert!(!args.iter().any(|a| a.contains("sop")));
    assert!(!dir.path().join("sop.md").exists());
}

#[test]
fn an_unwritable_directory_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("f");
    fs::write(&file, "x").unwrap();
    let err = write_launch_files(&file.join("sub"), "/bin/kairn", true).unwrap_err();
    assert!(err.contains("create"), "{err}");
}
