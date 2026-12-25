// Marker for mcp-lint: #[cfg(test)]
//! Which conversation and agent `M-x kiro --name NAME` starts.

use super::*;

fn registry_with_closed(name: &str, session: &str, agent: &str) -> KiroTabRegistry {
    let mut r = KiroTabRegistry::default();
    let tab = r.open(name, Some(session), None, Some(agent));
    let _ = tab;
    r.close(&txv_widgets::TabLabel::named("Kiro", name), 50);
    r
}

#[test]
fn a_closed_name_resumes_its_session_with_its_agent() {
    let r = registry_with_closed("review", "sess_1", "kairn-reviewer");
    let plan = LaunchPlan::for_name(&r, "review", false, &[]);
    assert_eq!(plan.resume(), Some("sess_1"));
    assert_eq!(plan.agent(), "reviewer", "the source agent, to patch again");
    assert_eq!(plan.resume_args(), ["--resume-id", "sess_1"]);
}

#[test]
fn new_starts_fresh_and_ignores_the_saved_agent() {
    let r = registry_with_closed("review", "sess_1", "kairn-reviewer");
    let plan = LaunchPlan::for_name(&r, "review", true, &[]);
    assert_eq!(plan.resume(), None);
    assert_eq!(plan.agent(), "kairn");
    assert!(plan.resume_args().is_empty());
}

#[test]
fn an_unknown_name_starts_fresh() {
    let plan = LaunchPlan::for_name(&KiroTabRegistry::default(), "x", false, &[]);
    assert_eq!(plan.resume(), None);
    assert_eq!(plan.agent(), "kairn");
}

#[test]
fn an_explicit_agent_wins() {
    let r = registry_with_closed("review", "sess_1", "kairn-reviewer");
    let plan = LaunchPlan::for_name(&r, "review", false, &["--agent=other"]);
    assert_eq!(plan.agent(), "other");
    assert_eq!(plan.resume(), Some("sess_1"));
}

#[test]
fn an_explicit_resume_id_is_recorded_but_not_added_twice() {
    for args in [&["--resume-id", "sess_9"][..], &["--resume-id=sess_9"][..]] {
        let plan = LaunchPlan::for_name(&KiroTabRegistry::default(), "x", false, args);
        assert_eq!(plan.resume(), Some("sess_9"), "{args:?}");
        assert!(plan.resume_args().is_empty(), "{args:?}");
    }
}

#[test]
fn option_value_reads_both_forms_and_not_the_next_option() {
    assert_eq!(option_value(&["--agent=a"], "--agent").as_deref(), Some("a"));
    assert_eq!(option_value(&["--agent", "a"], "--agent").as_deref(), Some("a"));
    assert_eq!(option_value(&["--agent", "--tui"], "--agent"), None);
    assert_eq!(option_value(&["--agent="], "--agent"), None);
    assert_eq!(option_value(&["--agents=a"], "--agent"), None);
}

#[test]
fn a_saved_resume_can_be_dropped_but_an_explicit_one_cannot() {
    let r = registry_with_closed("review", "sess_1", "kairn");
    let mut saved = LaunchPlan::for_name(&r, "review", false, &[]);
    assert_eq!(saved.saved_resume(), Some("sess_1"));
    saved.drop_saved_resume();
    assert_eq!(saved.resume(), None);
    let mut explicit = LaunchPlan::for_name(&r, "review", false, &["--resume-id=sess_9"]);
    assert_eq!(explicit.saved_resume(), None);
    explicit.drop_saved_resume();
    assert_eq!(explicit.resume(), Some("sess_9"));
}
