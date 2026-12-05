// Marker for mcp-lint: #[cfg(test)]
//! Every binding class has a help page from its live table, and the small
//! views (welcome, results) run their keys from the bindings too.

mod fixtures;
mod helpers;

use fixtures::keymap::{mx, status_row};
use fixtures::keys::key;
use helpers::{temp_project, TestHarness};
use kairn::help_topic_keys::help_entries;
use kairn::help_topics::generate_topic;
use txv_core::event::{KeyCode, KeyMod};

const H: u16 = 30;

#[test]
fn every_class_has_a_help_page_listing_its_keys() {
    let bindings = kairn::keymap::default_bindings();
    let entries = help_entries(&bindings);
    let classes: Vec<String> = bindings
        .read(|reg| reg.class_names().iter().map(|c| c.to_string()).collect())
        .unwrap_or_default();
    assert!(classes.len() >= 14, "{classes:?}");
    for class in classes.iter().filter(|c| *c != "global") {
        let page = generate_topic(class, &entries);
        assert!(page.contains(&format!("keymap list {class}")), "{class}:\n{page}");
        assert!(!page.starts_with("Unknown help topic"), "{class}");
    }
}

fn harness() -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[
        (
            "src/stock.rs",
            "pub fn reorder_point() -> u32 {\n    40 // TODO tune per site\n}\n",
        ),
        (
            "src/pick.rs",
            "pub fn pick_rate() -> f32 {\n    12.5 // TODO measure\n}\n",
        ),
    ]);
    let mut h = TestHarness::with_size(dir.path(), 120, H);
    h.run_cycles(2);
    (dir, h)
}

#[test]
fn the_welcome_tab_opens_the_command_line_from_its_binding() {
    let (_dir, mut h) = harness();
    key(&mut h, KeyCode::F(3), KeyMod::NONE);
    mx(&mut h, "keymap unbind welcome :");
    // `;` ends a Tcl command: brace it.
    mx(&mut h, "keymap bind welcome {;} command-line");
    key(&mut h, KeyCode::F(3), KeyMod::NONE);
    // The idle bar shows "M-x" where the command line opens.
    let prompt_open = |h: &TestHarness| !status_row(h, H).contains(" M-x ");
    key(&mut h, KeyCode::Char(':'), KeyMod::NONE);
    assert!(!prompt_open(&h), ": is unbound: {}", status_row(&h, H));
    key(&mut h, KeyCode::Char(';'), KeyMod::NONE);
    assert!(prompt_open(&h), "; opens it: {}", status_row(&h, H));
}

#[test]
fn a_results_tab_closes_with_its_rebound_key() {
    let (_dir, mut h) = harness();
    mx(&mut h, "keymap bind results x close");
    mx(&mut h, "keymap unbind results q");
    mx(&mut h, "grep TODO");
    for _ in 0..50 {
        h.run_cycles(2);
        if h.screen_text().contains("stock.rs") && h.screen_text().contains("pick.rs") {
            break;
        }
    }
    assert!(h.screen_text().contains("pick.rs"), "{}", h.screen_text());
    key(&mut h, KeyCode::Char('q'), KeyMod::NONE);
    assert!(
        h.screen_text().contains("pick.rs"),
        "q is unbound:\n{}",
        h.screen_text()
    );
    key(&mut h, KeyCode::Char('x'), KeyMod::NONE);
    h.run_cycles(2);
    assert!(
        !h.screen_text().contains("pick.rs"),
        "x closed it:\n{}",
        h.screen_text()
    );
}
