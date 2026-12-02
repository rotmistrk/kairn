// Marker for mcp-lint: #[cfg(test)]
//! What a selection in a rendered table looks like: `v` paints only the
//! characters of the cell it covers, on every screen row the cell wraps
//! over; `V` paints whole rows; Ctrl-V paints whole columns.

mod fixtures;
mod helpers;

use fixtures::keys::{escape, goto_line, key, keys};
use fixtures::md_tables::{rollout, HEADER, NARROW, WIDE};
use fixtures::screen::selected_text;
use fixtures::table_edit::tabs;
use txv_core::event::{KeyCode, KeyMod};

#[test]
fn v_paints_the_selected_characters_of_the_cell_and_nothing_else() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 2);
    tabs(&mut s, 2);
    keys(&mut s.h, "vee");
    let painted = selected_text(&s.h);
    // The last character, under the cursor, shows in the cursor's style.
    assert_eq!(
        painted,
        ["Drain th"],
        "from the cell start up to the cursor: {painted:?}"
    );
}

#[test]
fn v_across_a_wrapped_cell_paints_each_screen_row_only_where_selected() {
    let mut s = rollout(NARROW);
    goto_line(&mut s.h, HEADER + 3);
    tabs(&mut s, 2);
    keys(&mut s.h, "v$");
    let painted = selected_text(&s.h);
    assert!(painted.len() >= 2, "the cell takes several screen rows: {painted:?}");
    let all = painted.join(" ");
    for word in ["Compare", "latency", "regresse"] {
        assert!(all.contains(word), "{word} painted: {painted:?}");
    }
    for other in ["payments", "owner", "See https"] {
        assert!(!all.contains(other), "{other} is in another cell: {painted:?}");
    }
}

#[test]
fn the_selection_ends_with_escape_and_with_it_the_painting() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 2);
    tabs(&mut s, 2);
    keys(&mut s.h, "vee");
    assert!(!selected_text(&s.h).is_empty());
    escape(&mut s.h);
    assert!(selected_text(&s.h).is_empty());
}

#[test]
fn capital_v_paints_the_whole_row_text() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 2);
    keys(&mut s.h, "V");
    let painted = selected_text(&s.h).join(" ");
    for word in ["Drain", "sre", "Re-add"] {
        assert!(painted.contains(word), "{word} in the painted row: {painted}");
    }
    assert!(!painted.contains("payments"), "the next row is not selected");
}

#[test]
fn ctrl_v_paints_the_selected_columns_in_every_row() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 2);
    tabs(&mut s, 1);
    key(&mut s.h, KeyCode::Char('v'), KeyMod::CTRL);
    let painted = selected_text(&s.h).join(" ");
    for word in ["owner", "re", "payments", "growth", "identity"] {
        assert!(painted.contains(word), "{word} painted: {painted}");
    }
    assert!(!painted.contains("Drain"), "the next column is not");
}
