// Marker for mcp-lint: #[cfg(test)]
use super::*;

#[test]
fn labels_tell_the_agent() {
    assert_eq!(
        AgentKind::of_label(&TabLabel::named("Kiro", "1")),
        Some(AgentKind::Kiro)
    );
    assert_eq!(
        AgentKind::of_label(&TabLabel::named("Claude", "review")),
        Some(AgentKind::Claude)
    );
    assert_eq!(AgentKind::of_label(&TabLabel::named("Shell", "0")), None);
}

#[test]
fn a_new_registry_labels_its_tabs_with_the_agents_kind() {
    assert_eq!(
        AgentKind::Claude.new_registry().label_of_name("x"),
        TabLabel::named("Claude", "x")
    );
    assert_eq!(
        AgentKind::Kiro.new_registry().label_of_name("x"),
        TabLabel::named("Kiro", "x")
    );
}
