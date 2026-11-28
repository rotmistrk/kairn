// Marker for mcp-lint: #[cfg(test)]
//! Rendered Markdown tables: scrolling (sideways for a table too wide for
//! the pane, up and down through tall rows) and where the cursor is.

mod fixtures;
mod helpers;

use fixtures::keys::{escape, goto_line, keys};
use fixtures::md_tables::{assert_frame_straight, line_of, rollout, HEADER, WIDE};
use fixtures::plans::tickets_doc;
use fixtures::screen::{cursor_line, framed_table, screen_rows};
use fixtures::session::open_session;
use txv_core::event::{KeyCode, KeyMod};

/// Width where the ticket table's summaries wrap.
const NARROW: u16 = 100;

#[test]
fn a_table_wider_than_the_pane_scrolls_sideways_with_the_cursor() {
    let mut s = rollout(50);
    goto_line(&mut s.h, HEADER + 2);
    keys(&mut s.h, "0");
    let start = screen_rows(&s.h).join("\n");
    assert!(
        start.contains("step") && start.contains("owner"),
        "left columns first:\n{start}"
    );
    assert!(
        !start.contains("rollback"),
        "the last column's title is out of view:\n{start}"
    );
    keys(&mut s.h, "$");
    let rows = screen_rows(&s.h);
    let header = rows
        .iter()
        .find(|r| r.contains("what happens"))
        .cloned()
        .unwrap_or_default();
    assert!(header.contains("rollback"), "last column in view: {header}");
    assert!(!header.contains("step"), "the first column scrolled out: {header}");
    keys(&mut s.h, "0");
    let rows = screen_rows(&s.h);
    let header = rows
        .iter()
        .find(|r| r.contains("what happens"))
        .cloned()
        .unwrap_or_default();
    assert!(
        header.contains("step") && !header.contains("rollback"),
        "scrolled back: {header}"
    );
}

#[test]
fn paging_through_a_tall_table_keeps_the_cursor_row_on_screen() {
    let rows = 200;
    let doc = tickets_doc(rows);
    let first_row = line_of(&doc, "|--:|") + 1;
    let mut s = open_session("tickets.md", &doc, NARROW, 30);
    let token = |line: usize| format!("ticket-{:04}", line - first_row);
    goto_line(&mut s.h, first_row + 150);
    assert!(s.h.contains(&token(first_row + 150)), "{:#?}", screen_rows(&s.h));
    keys(&mut s.h, "gg");
    assert!(s.h.contains("Open tickets"), "top of the document");
    for _ in 0..25 {
        s.h.inject_key(KeyCode::Char('f'), KeyMod::CTRL);
        s.h.run_cycles(2);
        let line = cursor_line(&s.h);
        if line >= first_row && line < first_row + rows {
            assert!(
                s.h.contains(&token(line)),
                "cursor line {line} not on screen:\n{:#?}",
                screen_rows(&s.h)
            );
        }
    }
    keys(&mut s.h, "G");
    assert!(s.h.contains("End of the list"), "the end is reachable");
    for _ in 0..25 {
        s.h.inject_key(KeyCode::Char('b'), KeyMod::CTRL);
        s.h.run_cycles(2);
        let line = cursor_line(&s.h);
        if line >= first_row && line < first_row + rows {
            assert!(s.h.contains(&token(line)), "cursor line {line} not on screen going up");
        }
    }
}

#[test]
fn moving_down_row_by_row_never_loses_the_cursor_row() {
    let doc = tickets_doc(60);
    let first_row = line_of(&doc, "|--:|") + 1;
    let mut s = open_session("tickets.md", &doc, NARROW, 24);
    goto_line(&mut s.h, first_row);
    for i in 0..59 {
        keys(&mut s.h, "j");
        let want = format!("ticket-{:04}", i + 1);
        assert!(
            s.h.contains(&want),
            "after {} j: {want} missing:\n{:#?}",
            i + 1,
            screen_rows(&s.h)
        );
    }
}

#[test]
fn the_text_cursor_is_on_the_character_it_names() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, 1);
    keys(&mut s.h, "/Drain");
    s.h.inject_key(KeyCode::Enter, KeyMod::default());
    s.h.run_cycles(2);
    keys(&mut s.h, "i");
    let cursor =
        s.h.backend
            .cursor()
            .unwrap_or_else(|| panic!("insert mode has a hardware cursor"));
    let row = fixtures::screen::row_text(&s.h, cursor.y());
    let at: String = row.chars().skip(cursor.x() as usize).take(5).collect();
    assert_eq!(at, "Drain", "the bar cursor sits before the D in: {row}");
}

#[test]
fn typing_in_a_cell_widens_the_frame_as_you_type() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, 1);
    keys(&mut s.h, "/sre");
    s.h.inject_key(KeyCode::Enter, KeyMod::default());
    s.h.run_cycles(2);
    keys(&mut s.h, "ea");
    keys(&mut s.h, "-oncall-rotation-for-region-seven");
    let table = framed_table(&s.h);
    assert!(
        table.iter().any(|r| r.contains("sre-oncall-rotation-for-region-seven")),
        "{table:#?}"
    );
    assert_frame_straight(&table);
    escape(&mut s.h);
}
