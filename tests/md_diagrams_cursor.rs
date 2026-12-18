// Marker for mcp-lint: #[cfg(test)]
//! The cursor on a drawn diagram: one step over the block, no cursor shown,
//! a gutter mark; a tall picture scrolls inside its place; Enter or
//! `:md-diagrams flip` opens the text, moving off draws it again.

mod fixtures;
mod helpers;

use fixtures::diagrams::{tall, tall_close, SMALL, SMALL_CLOSE, SMALL_OPEN};
use fixtures::keys::{colon, goto_line, key, keys};
use fixtures::screen::{cursor_line, screen_rows};
use fixtures::session::{open_session, Session};
use txv_core::event::{KeyCode, KeyMod};

fn small() -> Session {
    open_session("flow.md", SMALL, 80, 30)
}

fn down(s: &mut Session) {
    keys(&mut s.h, "j");
}

fn up(s: &mut Session) {
    keys(&mut s.h, "k");
}

/// Rows of the screen with the block mark in the gutter.
fn marked_rows(s: &Session) -> usize {
    screen_rows(&s.h).iter().filter(|r| r.contains('▌')).count()
}

#[test]
fn j_and_k_step_over_the_block_as_one_line() {
    let mut s = small();
    goto_line(&mut s.h, 1);
    down(&mut s);
    assert_eq!(cursor_line(&s.h), SMALL_OPEN, "onto the block");
    down(&mut s);
    assert_eq!(cursor_line(&s.h), SMALL_CLOSE + 1, "past it, not into its text");
    up(&mut s);
    assert_eq!(cursor_line(&s.h), SMALL_OPEN, "back onto it");
    up(&mut s);
    assert_eq!(cursor_line(&s.h), 1);
}

#[test]
fn the_block_under_the_cursor_is_marked_in_the_gutter_and_has_no_cursor() {
    let mut s = small();
    goto_line(&mut s.h, 1);
    assert_eq!(marked_rows(&s), 0, "not on the block: no mark");
    assert!(helpers::cursor_at(&s.h).is_some(), "a cursor on plain text");
    down(&mut s);
    assert!(marked_rows(&s) >= 12, "every picture row: {}", s.h.screen_text());
    assert_eq!(
        helpers::cursor_at(&s.h),
        None,
        "no cursor on the picture:\n{}",
        s.h.screen_text()
    );
}

#[test]
fn enter_opens_the_text_and_moving_off_draws_it_again() {
    let mut s = small();
    goto_line(&mut s.h, 1);
    down(&mut s);
    key(&mut s.h, KeyCode::Enter, KeyMod::default());
    assert!(s.h.content_contains("sequenceDiagram"), "{}", s.h.screen_text());
    assert!(s.h.content_contains("A->>B: hi"));
    down(&mut s);
    down(&mut s);
    assert_eq!(cursor_line(&s.h), SMALL_OPEN + 2, "line by line inside the open text");
    goto_line(&mut s.h, SMALL_CLOSE + 1);
    assert!(!s.h.content_contains("sequenceDiagram"), "drawn again after leaving");
}

#[test]
fn md_diagrams_flip_opens_and_closes_the_block_under_the_cursor() {
    let mut s = small();
    goto_line(&mut s.h, 1);
    down(&mut s);
    colon(&mut s.h, "md-diagrams flip");
    assert!(s.h.content_contains("sequenceDiagram"));
    colon(&mut s.h, "md-diagrams flip");
    assert!(!s.h.content_contains("sequenceDiagram"));
    goto_line(&mut s.h, 1);
    colon(&mut s.h, "md-diagrams flip");
    let said =
        s.h.state
            .messages()
            .lock()
            .map(|r| r.entries().iter().any(|m| m.text().contains("No diagram here")));
    assert_eq!(said.ok(), Some(true), "the message ring says why");
}

#[test]
fn typing_on_a_picture_opens_the_text_and_does_not_edit() {
    let mut s = small();
    goto_line(&mut s.h, 1);
    down(&mut s);
    keys(&mut s.h, "x");
    assert!(s.h.content_contains("sequenceDiagram"), "opened");
    assert_eq!(s.on_disk(), SMALL);
}

#[test]
fn a_search_into_the_block_shows_its_text() {
    let mut s = small();
    goto_line(&mut s.h, 1);
    keys(&mut s.h, "/yo");
    key(&mut s.h, KeyCode::Enter, KeyMod::default());
    assert_eq!(cursor_line(&s.h), SMALL_OPEN + 3, "{}", s.h.screen_text());
    assert!(s.h.content_contains("B-->>A: yo"), "{}", s.h.screen_text());
}

#[test]
fn a_tall_picture_scrolls_inside_its_place_then_the_cursor_moves_on() {
    let messages = 40;
    let mut s = open_session("tall.md", &tall(messages), 80, 30);
    goto_line(&mut s.h, 1);
    down(&mut s);
    assert_eq!(cursor_line(&s.h), 2);
    assert!(s.h.content_contains("m0"), "the top of the picture first");
    assert!(!s.h.content_contains("m39"));
    let mut steps = 0;
    while cursor_line(&s.h) == 2 && steps < 50 {
        down(&mut s);
        steps += 1;
    }
    assert!(steps > 3, "several steps inside the picture: {steps}");
    assert_eq!(cursor_line(&s.h), tall_close(messages) + 1, "then off the block");
    up(&mut s);
    assert_eq!(cursor_line(&s.h), 2);
    assert!(
        s.h.content_contains("m39"),
        "coming back from below shows the end:\n{}",
        s.h.screen_text()
    );
}

#[test]
fn page_down_moves_the_picture_further_than_j() {
    let mut s = open_session("tall.md", &tall(60), 80, 30);
    goto_line(&mut s.h, 1);
    down(&mut s);
    key(&mut s.h, KeyCode::PageDown, KeyMod::default());
    let after_page = s.h.screen_text();
    assert_eq!(cursor_line(&s.h), 2, "still on the block");
    assert!(
        !after_page.contains("m0 ") && !after_page.contains(" m1 "),
        "{after_page}"
    );
}

#[test]
fn alt_d_flips_the_block_both_ways() {
    let mut s = small();
    goto_line(&mut s.h, 1);
    down(&mut s);
    key(&mut s.h, KeyCode::Char('d'), KeyMod::ALT);
    let ring: Vec<String> =
        s.h.state
            .messages()
            .lock()
            .map(|r| r.entries().iter().map(|m| m.text().to_string()).collect())
            .unwrap_or_default();
    assert!(s.h.content_contains("sequenceDiagram"), "opened: {ring:?}");
    key(&mut s.h, KeyCode::Char('d'), KeyMod::ALT);
    assert!(!s.h.content_contains("sequenceDiagram"), "drawn again");
}

#[test]
fn todo_notes_draw_diagrams_too() {
    use kairn::views::notes::NotesView;
    use txv_core::prelude::View;
    let mut notes = NotesView::new(SMALL, &kairn::keymap::default_bindings());
    notes.set_bounds(txv_core::geometry::Rect::new(0, 0, 60, 30));
    notes.draw();
    let text: String = (0..30)
        .map(|y| (0..60).map(|x| notes.buffer().cell(x, y).ch()).collect::<String>() + "\n")
        .collect();
    assert!(text.contains("┌───┐") && !text.contains("sequenceDiagram"), "{text}");
}

#[test]
fn arriving_on_a_block_with_problems_says_what_they_are() {
    let doc = "top\n```mermaid\nsequenceDiagram\nA->>B: ok\nwhat is this\nloop x\n```\nend\n";
    let mut s = open_session("bad.md", doc, 80, 30);
    goto_line(&mut s.h, 1);
    down(&mut s);
    let ring: Vec<String> =
        s.h.state
            .messages()
            .lock()
            .map(|r| r.entries().iter().map(|m| m.text().to_string()).collect())
            .unwrap_or_default();
    let said = ring.iter().find(|m| m.starts_with("Diagram at line 2"));
    assert_eq!(
        said.map(String::as_str),
        Some("Diagram at line 2: 1 error, 1 warning; line 3: cannot understand this line"),
        "{ring:?}"
    );
}
