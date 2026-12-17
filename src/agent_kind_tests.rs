// Marker for mcp-lint: #[cfg(test)]
use super::*;

#[test]
fn titles_tell_the_agent() {
    assert_eq!(AgentKind::of_title("Kiro:1"), Some(AgentKind::Kiro));
    assert_eq!(AgentKind::of_title("Claude:review"), Some(AgentKind::Claude));
    assert_eq!(AgentKind::of_title("Shell:0"), None);
}

#[test]
fn a_new_registry_names_its_tabs_with_the_agents_prefix() {
    assert_eq!(AgentKind::Claude.new_registry().title_of_name("x"), "Claude:x");
    assert_eq!(AgentKind::Kiro.new_registry().title_of_name("x"), "Kiro:x");
}
