// Marker for mcp-lint: #[cfg(test)]
//! The tab registry: stable ids, sessions, renames, saved state.

use std::collections::BTreeMap;

use super::{KiroTabRegistry, Renamed};
use crate::session::schema::{KiroSessionState, KiroTabState, KiroTabStatus};
use txv_widgets::TabLabel;

/// The label of Kiro tab `name`.
fn k(name: &str) -> TabLabel {
    TabLabel::named("Kiro", name)
}

#[test]
fn every_tab_gets_its_own_id() {
    let mut r = KiroTabRegistry::default();
    let a = r.register(&k("0"));
    let b = r.register(&k("1"));
    assert_ne!(a, b);
    assert_eq!(r.tab_id_of(&k("0")), Some(a.as_str()));
    assert_eq!(r.label_of(&b), Some(k("1")));
}

#[test]
fn rename_keeps_the_tab_id_and_session() {
    let mut r = KiroTabRegistry::default();
    let id = r.register(&k("0"));
    assert!(r.bind_session(&id, "sess_1"));
    assert_eq!(r.rename(&k("0"), &k("review")), Ok(Renamed::Done));
    assert_eq!(r.tab_id_of(&k("review")), Some(id.as_str()));
    assert_eq!(r.session_of(&id), Some("sess_1"));
    assert!(!r.contains(&k("0")));
}

#[test]
fn rename_onto_an_open_name_is_refused() {
    let mut r = KiroTabRegistry::default();
    r.register(&k("a"));
    r.register(&k("b"));
    assert!(r.rename(&k("a"), &k("b")).is_err());
    assert!(r.contains(&k("a")) && r.contains(&k("b")));
}

#[test]
fn rename_onto_a_closed_name_replaces_it() {
    let mut r = KiroTabRegistry::default();
    let old = r.open("b", Some("sess_old"), None, None);
    r.close(&k("b"), 50);
    let a = r.register(&k("a"));
    assert_eq!(r.rename(&k("a"), &k("b")), Ok(Renamed::ReplacedClosed));
    assert_eq!(r.tab_id_of(&k("b")), Some(a.as_str()));
    assert_eq!(r.session_of(&old), None, "the closed entry is gone");
}

#[test]
fn renaming_something_else_does_nothing() {
    let mut r = KiroTabRegistry::default();
    assert_eq!(
        r.rename(&TabLabel::named("Shell", "0"), &TabLabel::named("Shell", "x")),
        Ok(Renamed::NotKiro)
    );
    assert_eq!(r.rename(&k("gone"), &k("x")), Ok(Renamed::NotKiro));
}

#[test]
fn bind_session_reports_changes_only() {
    let mut r = KiroTabRegistry::default();
    let id = r.register(&k("0"));
    assert!(r.bind_session(&id, "sess_1"));
    assert!(!r.bind_session(&id, "sess_1"), "same id again changes nothing");
    assert!(r.bind_session(&id, "sess_2"), "a new session replaces the old");
    assert!(!r.bind_session("unknown", "sess_3"));
}

#[test]
fn state_round_trip_keeps_order_ids_sessions_and_history() {
    let mut r = KiroTabRegistry::default();
    let b = r.open("b", Some("sess_b"), None, Some("kairn"));
    r.open("a", None, None, None);
    r.open("old", Some("sess_old"), None, Some("kairn-x"));
    r.close(&k("old"), 50);
    let back = KiroTabRegistry::from_state(&r.to_state(), &[]);
    let mut open = Vec::new();
    back.visit_open(&mut |name, _| open.push(name.to_string()));
    assert_eq!(open, ["b", "a"], "opening order, not alphabetical");
    assert_eq!(back.tab_id_of(&k("b")), Some(b.as_str()));
    assert_eq!(back.session_of(&b), Some("sess_b"));
    let old = back
        .entry("old")
        .map(|e| (e.open, e.session_id.clone(), e.agent.clone()));
    assert_eq!(old, Some((false, Some("sess_old".into()), Some("kairn-x".into()))));
}

#[test]
fn the_old_list_format_is_read_as_open_tabs() {
    let legacy = vec![
        KiroSessionState::new("Kiro:review", Some("sess_1"), Some("t1"), Some("kairn")),
        KiroSessionState::new("Kiro:0", None, None, None),
    ];
    let r = KiroTabRegistry::from_state(&BTreeMap::new(), &legacy);
    let mut open = Vec::new();
    r.visit_open(&mut |name, _| open.push(name.to_string()));
    assert_eq!(open, ["review", "0"]);
    assert_eq!(r.tab_id_of(&k("review")), Some("t1"));
    assert_eq!(r.session_of("t1"), Some("sess_1"));
    assert!(r.tab_id_of(&k("0")).is_some(), "a fresh id is made");
}

#[test]
fn an_old_file_without_tab_ids_or_agents_parses() {
    let json = r#"{"name":"Kiro:0","session_id":"sess_9"}"#;
    let s: KiroSessionState = serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"));
    let r = KiroTabRegistry::from_state(&BTreeMap::new(), &[s]);
    let id = r.tab_id_of(&k("0")).map(str::to_string).unwrap_or_default();
    assert_eq!(r.session_of(&id), Some("sess_9"));
}

#[test]
fn saved_tabs_with_bad_names_or_missing_fields_still_load() {
    let json = r#"{"my tab!": {"state": "open"}, "!!!": {"state": "closed"}, "x": {}}"#;
    let tabs: BTreeMap<String, KiroTabState> = serde_json::from_str(json).unwrap_or_else(|e| panic!("{e}"));
    let r = KiroTabRegistry::from_state(&tabs, &[]);
    assert!(r.contains(&k("my-tab")), "the name is cleaned up");
    assert!(r.contains(&k("x")), "a missing state means open");
    assert!(r.entry("!!!").is_none());
    assert_eq!(tabs.get("x").map(KiroTabState::status), Some(KiroTabStatus::Open));
}

#[test]
fn loading_is_not_a_change_to_save() {
    let mut r = KiroTabRegistry::default();
    r.open("a", None, None, None);
    let mut loaded = KiroTabRegistry::from_state(&r.to_state(), &[]);
    assert!(!loaded.take_dirty());
}
