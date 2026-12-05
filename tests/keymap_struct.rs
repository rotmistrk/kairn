// Marker for mcp-lint: #[cfg(test)]
//! Class `struct` (JSON tree): keys come from the live bindings.

mod fixtures;
mod helpers;

use fixtures::keymap::mx;
use fixtures::keys::keys;
use fixtures::session::{open_session, Session};

/// A service config with a few top-level sections.
const CONFIG: &str = r#"{
  "service": "picking-api",
  "port": 8443,
  "replicas": 3,
  "region": "us-east-2"
}
"#;

fn session() -> Session {
    open_session("deploy.json", CONFIG, 100, 30)
}

fn on_screen(s: &Session, text: &str) -> bool {
    s.h.screen_text().contains(text)
}

#[test]
fn a_rebound_key_runs_the_action_and_the_old_key_stops() {
    let mut s = session();
    // Rows: the object, then its keys in order: port first.
    assert!(on_screen(&s, "8443"), "{}", s.h.screen_text());
    mx(&mut s.h, "keymap unbind struct d");
    keys(&mut s.h, "jd");
    assert!(on_screen(&s, "8443"), "d no longer deletes:\n{}", s.h.screen_text());
    mx(&mut s.h, "keymap bind struct x delete");
    keys(&mut s.h, "x");
    assert!(!on_screen(&s, "8443"), "x deletes port:\n{}", s.h.screen_text());
    assert!(on_screen(&s, "picking-api"), "only port:\n{}", s.h.screen_text());
}

#[test]
fn the_help_page_lists_the_live_bindings() {
    let mut s = session();
    mx(&mut s.h, "keymap bind struct x delete");
    mx(&mut s.h, "help struct");
    let screen = s.h.screen_text();
    assert!(
        screen.contains("d, x") && screen.contains("delete — Delete the node"),
        "{screen}"
    );
}
