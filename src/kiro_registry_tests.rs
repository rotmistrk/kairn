// Marker for mcp-lint: #[cfg(test)]
//! The tab registry: stable ids, session binding, order, persistence.

use super::KiroTabRegistry;
use crate::session::schema::KiroSessionState;

#[test]
fn every_tab_gets_its_own_id() {
    let mut r = KiroTabRegistry::default();
    let a = r.register("Kiro:0");
    let b = r.register("Kiro:1");
    assert_ne!(a, b);
    assert_eq!(r.tab_id_of("Kiro:0"), Some(a.as_str()));
    assert_eq!(r.title_of(&b), Some("Kiro:1"));
}

#[test]
fn rename_keeps_the_tab_id_and_session() {
    let mut r = KiroTabRegistry::default();
    let id = r.register("Kiro:0");
    assert!(r.bind_session(&id, "sess_1"));
    r.rename("Kiro:0", "Kiro:review");
    assert_eq!(r.tab_id_of("Kiro:review"), Some(id.as_str()));
    assert_eq!(r.session_of(&id), Some("sess_1"));
    assert!(!r.contains("Kiro:0"));
}

#[test]
fn bind_session_reports_changes_only() {
    let mut r = KiroTabRegistry::default();
    let id = r.register("Kiro:0");
    assert!(r.bind_session(&id, "sess_1"));
    assert!(!r.bind_session(&id, "sess_1"), "same id again changes nothing");
    assert!(r.bind_session(&id, "sess_2"), "a new session replaces the old");
    assert!(!r.bind_session("unknown", "sess_3"));
}

#[test]
fn remove_forgets_the_tab() {
    let mut r = KiroTabRegistry::default();
    r.register("Kiro:0");
    r.remove("Kiro:0");
    assert_eq!(r.count(), 0);
    assert_eq!(r.tab_id_of("Kiro:0"), None);
}

#[test]
fn state_round_trip_keeps_order_ids_and_sessions() {
    let mut r = KiroTabRegistry::default();
    let a = r.register("Kiro:b");
    r.register("Kiro:a");
    r.bind_session(&a, "sess_1");
    let state = r.to_state();
    let names: Vec<&str> = state.iter().map(KiroSessionState::name).collect();
    assert_eq!(names, ["Kiro:b", "Kiro:a"], "tab order, not alphabetical");
    let back = KiroTabRegistry::from_state(&state);
    assert_eq!(back.tab_id_of("Kiro:b"), Some(a.as_str()));
    assert_eq!(back.session_of(&a), Some("sess_1"));
}

#[test]
fn old_state_without_tab_id_still_loads() {
    let json = r#"{"name":"Kiro:0","session_id":"sess_9"}"#;
    let s: KiroSessionState = serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(s.tab_id(), None);
    let r = KiroTabRegistry::from_state(&[s]);
    let id = r.tab_id_of("Kiro:0").map(str::to_string);
    assert!(id.is_some(), "a fresh id is made");
    assert_eq!(r.session_of(&id.unwrap_or_default()), Some("sess_9"));
}

#[test]
fn registering_a_title_twice_keeps_one_record() {
    let mut r = KiroTabRegistry::default();
    r.register("Kiro:0");
    r.register("Kiro:0");
    assert_eq!(r.count(), 1);
}
