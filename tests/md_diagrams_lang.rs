// Marker for mcp-lint: #[cfg(test)]
//! Language help for diagram text: colours and underlines when a block is
//! shown as text, a gutter sign for problems, the Problems list, Ctrl-N
//! completion of keywords, arrows and names.

mod fixtures;
mod helpers;

use fixtures::keys::{goto_line, key, keys};
use fixtures::session::{open_session, Session};
use kairn::handler::downcast_desktop;
use kairn::slots::{find_view_mut, SlotId};
use kairn::views::problems::ProblemsView;
use txv_core::event::{KeyCode, KeyMod};
use txv_core::palette::{palette, StyleId};

/// Line 1 title, block on lines 2-6 (line 5 is broken), line 7 after.
const DOC: &str = "# Talk\n```mermaid\nsequenceDiagram\nAlice->>Bob: hi\nwhat is this\n```\nafter\n";

fn session() -> Session {
    let mut s = open_session("talk.md", DOC, 100, 40);
    s.h.run_cycles(3);
    s
}

/// The screen cell holding the first `text` on screen: (x, y).
fn find(s: &Session, text: &str) -> Option<(u16, u16)> {
    let buf = s.h.backend.buffer()?;
    let first = text.chars().next()?;
    for y in 0..buf.height() {
        for x in 0..buf.width() {
            if buf.cell(x, y).ch() != first {
                continue;
            }
            let here: String = (x..buf.width())
                .take(text.chars().count())
                .map(|i| buf.cell(i, y).ch())
                .collect();
            if here == text {
                return Some((x, y));
            }
        }
    }
    None
}

fn open_as_text(s: &mut Session) {
    goto_line(&mut s.h, 1);
    keys(&mut s.h, "j");
    key(&mut s.h, KeyCode::Enter, KeyMod::default());
    s.h.run_cycles(3);
}

#[test]
fn a_block_shown_as_text_has_coloured_tokens() {
    let mut s = session();
    open_as_text(&mut s);
    let (x, y) = find(&s, "sequenceDiagram").unwrap_or_else(|| panic!("{}", s.h.screen_text()));
    let fg = s.h.backend.buffer().map(|b| b.cell(x, y).style().fg());
    assert_eq!(fg, Some(palette().style(StyleId::StateInfo).fg()), "keyword colour");
    let (ax, ay) = find(&s, "->>").unwrap_or_else(|| panic!("no arrow"));
    let afg = s.h.backend.buffer().map(|b| b.cell(ax, ay).style().fg());
    assert_eq!(afg, Some(palette().style(StyleId::StateWarning).fg()), "arrow colour");
}

#[test]
fn a_broken_line_is_underlined_and_signed_in_the_gutter() {
    let mut s = session();
    open_as_text(&mut s);
    let (x, y) = find(&s, "what is this").unwrap_or_else(|| panic!("{}", s.h.screen_text()));
    let attrs = s.h.backend.buffer().map(|b| b.cell(x, y).style().attrs());
    assert!(attrs.is_some_and(|a| a.underline_val()), "underlined: {attrs:?}");
    let row: String = (0..x)
        .filter_map(|i| s.h.backend.buffer().map(|b| b.cell(i, y).ch()))
        .collect();
    assert!(row.contains('●'), "gutter sign on the broken line: {row:?}");
}

#[test]
fn a_drawn_block_with_problems_signs_its_first_line() {
    let s = session();
    let rows = fixtures::screen::screen_rows(&s.h);
    let fence = rows
        .iter()
        .find(|r| r.contains('┌'))
        .unwrap_or_else(|| panic!("{rows:#?}"));
    assert!(fence.contains('●'), "{fence}");
}

#[test]
fn problems_are_listed_and_cleared_when_fixed() {
    let mut s = session();
    let count = |s: &mut Session| {
        let d = downcast_desktop(s.h.program.desktop_mut()).unwrap_or_else(|| panic!("desktop"));
        find_view_mut::<ProblemsView>(d, SlotId::Tools).map(|p| (p.count(), p.error_count()))
    };
    assert_eq!(count(&mut s), Some((1, 1)), "one error from the diagram");
    open_as_text(&mut s);
    goto_line(&mut s.h, 5);
    keys(&mut s.h, "dd");
    s.h.run_cycles(3);
    assert_eq!(count(&mut s), Some((0, 0)), "fixed: the list is empty again");
}

#[test]
fn ctrl_n_offers_names_and_keywords_inside_a_block_shown_as_text() {
    let mut s = session();
    open_as_text(&mut s);
    goto_line(&mut s.h, 4);
    keys(&mut s.h, "A ");
    key(&mut s.h, KeyCode::Char('n'), KeyMod::CTRL);
    s.h.run_cycles(3);
    let screen = s.h.screen_text();
    // Names first, then keywords (arrows follow below what the list shows).
    for offer in ["Alice           name", "Bob             name", "participant  keyword"] {
        assert!(screen.contains(offer), "{offer}:\n{screen}");
    }
}
