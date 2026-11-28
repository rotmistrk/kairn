// Marker for mcp-lint: #[cfg(test)]
//! Rendered Markdown tables fit the pane: long cells wrap inside their
//! columns, long words are cut, `<br>` breaks lines, wide characters keep
//! the frame straight.

mod fixtures;
mod helpers;

use fixtures::keys::goto_line;
use fixtures::md_tables::{assert_frame_straight, rollout, HEADER, NARROW, WIDE};
use fixtures::plans::ROLLBACK_URL;
use fixtures::screen::{framed_table, screen_rows};
use fixtures::session::open_session;

#[test]
fn a_table_that_fits_is_not_wrapped_and_a_narrow_pane_wraps_it() {
    let mut wide = rollout(WIDE);
    goto_line(&mut wide.h, HEADER + 2);
    let sentence = "Drain the canary pool, then shift 5% of traffic";
    assert!(
        wide.h.contains(sentence),
        "one line per row when it fits:\n{:#?}",
        framed_table(&wide.h)
    );
    assert_frame_straight(&framed_table(&wide.h));

    let mut narrow = rollout(NARROW);
    goto_line(&mut narrow.h, HEADER + 2);
    assert!(!narrow.h.contains(sentence), "wrapped in a narrow pane");
    let table = framed_table(&narrow.h);
    assert_frame_straight(&table);
    let text = table.join(" ");
    for word in ["Drain", "traffic", "Re-add", "owner"] {
        assert!(text.contains(word), "{word} still shown: {table:#?}");
    }
    assert!(table.len() > 9, "wrapped rows make it taller: {}", table.len());
}

#[test]
fn long_cells_wrap_in_the_first_middle_and_last_column() {
    let long = "Drain the canary pool and wait for the error budget to recover before shifting traffic";
    let tables = [
        format!("| {long} | b | c |\n|---|---|---|\n| {long} | 2 | 3 |\n| x | y | z |"),
        format!("| a | {long} | c |\n|---|---|---|\n| 1 | {long} | 3 |\n| x | y | z |"),
        format!("| a | b | {long} |\n|---|---|---|\n| 1 | 2 | {long} |\n| x | y | z |"),
    ];
    for (i, table) in tables.iter().enumerate() {
        let mut s = open_session("cols.md", &format!("# Columns\n\n{table}\n"), 90, 40);
        goto_line(&mut s.h, 4);
        let t = framed_table(&s.h);
        assert_frame_straight(&t);
        assert!(!s.h.contains(long), "column {i} wrapped");
        let words = t.join(" ");
        for w in ["canary", "budget", "shifting", "traffic"] {
            assert!(words.contains(w), "column {i}: {w} missing in {t:#?}");
        }
        assert_eq!(s.on_disk(), format!("# Columns\n\n{table}\n"), "file is untouched");
    }
}

#[test]
fn a_word_longer_than_its_column_is_cut_with_a_mark() {
    let mut s = rollout(NARROW);
    goto_line(&mut s.h, HEADER + 3);
    let table = framed_table(&s.h);
    assert_frame_straight(&table);
    assert!(table.iter().any(|r| r.contains('›')), "continuation mark: {table:#?}");
    assert!(!s.h.contains(ROLLBACK_URL), "the URL is cut");
    assert!(s.h.contains("https://example"), "the start of the URL is shown");
}

#[test]
fn br_tags_break_lines_and_escaped_pipes_show_as_pipes() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, 8);
    let rows = screen_rows(&s.h);
    let first = rows.iter().position(|r| r.contains("Compare p99 latency"));
    let second = rows.iter().position(|r| r.contains("Stop if either regresses"));
    assert!(first.is_some() && second.is_some(), "{rows:#?}");
    assert!(second > first, "the text after <br> is on a later row");
    assert!(!s.h.contains("<br>"), "the tag itself is not shown");
    assert!(
        s.h.contains("Use the | operator only inside a code block"),
        "\\| shows as |"
    );
    assert!(!s.h.contains("\\|"));
}

#[test]
fn wide_characters_keep_the_frame_straight() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, 9);
    let table = framed_table(&s.h);
    assert!(table.iter().any(|r| r.contains("山田太郎")), "{table:#?}");
    assert_frame_straight(&table);
}

#[test]
fn the_pane_resizing_refits_the_table() {
    let mut s = rollout(WIDE);
    goto_line(&mut s.h, HEADER + 2);
    let before = framed_table(&s.h);
    let wide = before[0].chars().count();
    s.h.backend.set_size(NARROW, 50);
    s.h.run_cycles(3);
    let after = framed_table(&s.h);
    assert_frame_straight(&after);
    assert!(
        after[0].chars().count() < wide,
        "narrower: {} vs {wide}",
        after[0].chars().count()
    );
    assert!(after.len() > before.len(), "wrapped rows are taller");
}
