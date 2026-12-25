// Marker for mcp-lint: #[cfg(test)]
//! Closed tabs: kept with their session, capped, named, offered for completion.

use super::KiroTabRegistry;
use txv_widgets::TabLabel;

/// The label of Kiro tab `name`.
fn k(name: &str) -> TabLabel {
    TabLabel::named("Kiro", name)
}

fn open_with_session(r: &mut KiroTabRegistry, name: &str) {
    let tab = r.open(name, None, None, None);
    r.bind_session(&tab, &format!("sess_{name}"));
}

#[test]
fn a_closed_tab_with_a_session_is_kept_for_reopening() {
    let mut r = KiroTabRegistry::default();
    open_with_session(&mut r, "review");
    r.close(&k("review"), 50);
    assert!(!r.contains(&k("review")), "not open any more");
    let e = r.entry("review").map(|e| (e.open, e.session_id.clone()));
    assert_eq!(e, Some((false, Some("sess_review".into()))));
    assert_eq!(r.count(), 0);
}

#[test]
fn a_closed_tab_without_a_session_is_forgotten() {
    let mut r = KiroTabRegistry::default();
    r.register(&k("review"));
    r.close(&k("review"), 50);
    assert!(r.entry("review").is_none());
}

#[test]
fn the_history_keeps_the_newest_closed_tabs() {
    let mut r = KiroTabRegistry::default();
    for (i, name) in ["a", "b", "c"].iter().enumerate() {
        open_with_session(&mut r, name);
        r.close(&k(&name), 50);
        if let Some(e) = r.entries.get_mut(*name) {
            e.last_used = 100 + i as u64;
        }
    }
    open_with_session(&mut r, "open-one");
    r.trim_history(2);
    assert!(r.entry("a").is_none(), "the oldest closed one goes");
    assert!(r.entry("b").is_some() && r.entry("c").is_some());
    r.trim_history(0);
    assert!(r.contains(&k("open-one")), "open tabs are never dropped");
    assert_eq!(r.entries.len(), 1);
}

#[test]
fn the_next_number_skips_open_and_named_tabs() {
    let mut r = KiroTabRegistry::default();
    assert_eq!(r.next_number(), "0");
    r.register(&k("0"));
    open_with_session(&mut r, "1");
    r.close(&k("1"), 50);
    r.register(&k("3"));
    assert_eq!(r.next_number(), "2", "1 is closed but saved, 2 is free");
    r.close(&k("0"), 50);
    assert_eq!(r.next_number(), "0", "a closed tab without a session frees its number");
}

#[test]
fn named_tabs_are_published_newest_first_open_and_closed() {
    let mut r = KiroTabRegistry::default();
    for name in ["old", "new"] {
        open_with_session(&mut r, name);
        r.close(&k(&name), 50);
    }
    open_with_session(&mut r, "still-open");
    for (name, t) in [("old", 1), ("new", 3), ("still-open", 2)] {
        if let Some(e) = r.entries.get_mut(name) {
            e.last_used = t;
        }
    }
    r.publish_names();
    let tabs: Vec<(String, bool)> = r
        .named_tabs()
        .lock()
        .map(|l| l.iter().map(|t| (t.name().to_string(), t.is_open())).collect())
        .unwrap_or_default();
    let want = [("new", false), ("still-open", true), ("old", false)];
    assert_eq!(tabs, want.map(|(n, o)| (n.to_string(), o)));
}

#[test]
fn closing_twice_or_closing_another_tab_is_harmless() {
    let mut r = KiroTabRegistry::default();
    open_with_session(&mut r, "a");
    r.close(&k("a"), 50);
    r.close(&k("a"), 50);
    r.close(&TabLabel::named("Shell", "0"), 50);
    assert_eq!(r.entry("a").map(|e| e.open), Some(false));
}
