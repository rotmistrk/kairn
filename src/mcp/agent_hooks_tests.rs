// Marker for mcp-lint: #[cfg(test)]
//! Installing the session-id hook into Kiro agent files.

use super::*;

fn agent(v: Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}

fn commands(hooks: &Value) -> Vec<String> {
    hooks
        .as_array()
        .map(|l| {
            l.iter()
                .filter_map(|h| {
                    h.get("action")
                        .and_then(|a| a.get("command"))
                        .or_else(|| h.get("command"))
                        .and_then(Value::as_str)
                        .map(str::to_string)
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn an_agent_without_hooks_gets_the_array_form() {
    let mut a = agent(json!({"name": "x"}));
    install_hooks(&mut a, "/usr/bin/kairn");
    let hooks = &a["hooks"];
    assert_eq!(hooks[0]["name"], "kairn-prompt");
    assert_eq!(hooks[0]["trigger"], "UserPromptSubmit");
    assert_eq!(hooks[0]["action"]["type"], "command");
    assert_eq!(hooks[0]["timeout"], 5);
}

#[test]
fn the_command_is_a_no_op_outside_kairn_and_always_exits_zero() {
    let cmd = hook_command("/usr/bin/kairn");
    assert!(cmd.starts_with("[ -z \"$KAIRN_TAB\" ] ||"), "{cmd}");
    assert!(cmd.contains("'/usr/bin/kairn' --report-event"), "{cmd}");
    assert!(cmd.ends_with("; exit 0"), "{cmd}");
}

#[test]
fn a_path_with_spaces_and_quotes_is_quoted() {
    let cmd = hook_command("/home/o'neil/my kairn");
    assert!(cmd.contains(r"'/home/o'\''neil/my kairn'"), "{cmd}");
}

#[test]
fn existing_array_hooks_stay_and_ours_is_replaced_not_doubled() {
    let mut a = agent(json!({"hooks": [
        {"name": "mine", "trigger": "Stop", "action": {"type": "command", "command": "echo hi"}},
        {"name": "kairn-prompt", "trigger": "UserPromptSubmit",
         "action": {"type": "command", "command": "old"}}
    ]}));
    install_hooks(&mut a, "/k");
    install_hooks(&mut a, "/k");
    let list = a["hooks"].as_array().cloned().unwrap_or_default();
    assert_eq!(list.len(), 2, "{list:?}");
    assert_eq!(list[0]["name"], "mine");
    let cmds = commands(&a["hooks"]);
    assert!(cmds.iter().any(|c| c == "echo hi"));
    assert_eq!(cmds.iter().filter(|c| c.contains("--report-event")).count(), 1);
    assert!(!cmds.iter().any(|c| c == "old"));
}

#[test]
fn the_old_object_form_keeps_its_hooks_and_gets_ours_in_user_prompt_submit() {
    let mut a = agent(json!({"hooks": {
        "stop": [{"command": "echo stopped"}],
        "userPromptSubmit": [{"command": "echo before"}]
    }}));
    install_hooks(&mut a, "/k");
    install_hooks(&mut a, "/k");
    assert_eq!(a["hooks"]["stop"][0]["command"], "echo stopped");
    let cmds = commands(&a["hooks"]["userPromptSubmit"]);
    assert_eq!(cmds.len(), 2, "{cmds:?}");
    assert_eq!(cmds[0], "echo before");
    assert!(cmds[1].contains("--report-event"));
}

#[test]
fn the_object_form_without_that_trigger_gets_it() {
    let mut a = agent(json!({"hooks": {"stop": [{"command": "echo stopped"}]}}));
    install_hooks(&mut a, "/k");
    assert_eq!(commands(&a["hooks"]["userPromptSubmit"]).len(), 1);
}

#[test]
fn has_hook_sees_both_forms_and_nothing() {
    let mut array = agent(json!({}));
    install_hooks(&mut array, "/k");
    assert!(has_hook(&Value::Object(array)));
    let mut object = agent(json!({"hooks": {}}));
    install_hooks(&mut object, "/k");
    assert!(has_hook(&Value::Object(object)));
    assert!(!has_hook(&json!({"name": "x"})));
    assert!(!has_hook(&json!({"hooks": [{"name": "mine"}]})));
}
