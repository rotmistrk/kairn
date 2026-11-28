// Marker for mcp-lint: #[cfg(test)]
use super::*;

const NOTES: &str = "rolling restart of the canary pool, then verify the error budget";

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

fn lines(text: &[char], rows: &[WrapRow]) -> Vec<String> {
    rows.iter().map(|r| text[r.start()..r.end()].iter().collect()).collect()
}

#[test]
fn text_that_fits_is_one_row() {
    let text = chars("drain the pool");
    let rows = wrap(&text, 20);
    assert_eq!(rows, vec![WrapRow::new(0, 14, 14, false)]);
    assert_eq!(
        wrap(&[], 20),
        vec![WrapRow::new(0, 0, 0, false)],
        "an empty cell is one empty row"
    );
}

#[test]
fn words_wrap_greedily_at_spaces() {
    let text = chars(NOTES);
    let rows = wrap(&text, 20);
    assert_eq!(
        lines(&text, &rows),
        [
            "rolling restart of",
            "the canary pool,",
            "then verify the",
            "error budget"
        ]
    );
    assert!(rows.iter().all(|r| !r.broken()));
}

#[test]
fn a_word_exactly_the_width_stays_whole() {
    let text = chars("abcde fghij");
    assert_eq!(lines(&text, &wrap(&text, 5)), ["abcde", "fghij"]);
}

#[test]
fn a_word_longer_than_the_column_is_cut_with_a_mark_column() {
    let url = "https://example.com/runbooks/rollback-procedure";
    let text = chars(url);
    let rows = wrap(&text, 12);
    let parts = lines(&text, &rows);
    assert_eq!(parts[0], "https://exa", "11 characters and the mark column");
    assert!(rows[..rows.len() - 1].iter().all(WrapRow::broken));
    assert!(!rows[rows.len() - 1].broken(), "the last piece has no mark");
    assert_eq!(parts.concat(), url, "nothing lost");
}

#[test]
fn a_long_word_after_short_ones_starts_on_its_own_row() {
    let text = chars("see https://example.com/runbooks/rollback now");
    let rows = wrap(&text, 14);
    let parts = lines(&text, &rows);
    assert_eq!(parts[0], "see", "the cut word moves to the next row first");
    assert!(parts[1].starts_with("https://exam"), "{parts:?}");
    assert_eq!(parts.last().map(String::as_str), Some("now"));
}

#[test]
fn break_characters_end_rows() {
    let text = chars(&format!("first line{BREAK}second line"));
    assert_eq!(lines(&text, &wrap(&text, 30)), ["first line", "second line"]);
    let text = chars(&format!("a{BREAK}{BREAK}c"));
    assert_eq!(lines(&text, &wrap(&text, 30)), ["a", "", "c"], "a blank line between");
    let text = chars(&format!("a{BREAK}"));
    assert_eq!(
        lines(&text, &wrap(&text, 30)),
        ["a", ""],
        "a trailing break leaves an empty row"
    );
}

#[test]
fn wide_characters_count_two_and_break_between_each_other() {
    let text = chars("你好世界你好世界");
    let rows = wrap(&text, 10);
    assert_eq!(
        lines(&text, &rows),
        ["你好世界你", "好世界"],
        "5 wide characters fill 10 columns"
    );
    assert!(
        rows.iter().all(|r| !r.broken()),
        "no mark needed between CJK characters"
    );
    assert_eq!(widest_line(&text), 16);
}

#[test]
fn widest_line_looks_at_each_line_of_a_cell() {
    let text = chars(&format!("short{BREAK}a much longer second line"));
    assert_eq!(widest_line(&text), 25);
    assert_eq!(widest_line(&[]), 0);
}

#[test]
fn positions_map_to_rows_and_back() {
    let text = chars(NOTES);
    let rows = wrap(&text, 20);
    assert_eq!(position(&text, &rows, 0), (0, 0));
    assert_eq!(position(&text, &rows, 8), (0, 8));
    assert_eq!(
        position(&text, &rows, 18),
        (0, 18),
        "the space the break replaced ends row 0"
    );
    assert_eq!(position(&text, &rows, 19), (1, 0), "the first letter of row 1");
    assert_eq!(position(&text, &rows, text.len()), (3, 12), "the end of the text");
    assert_eq!(index_at(&text, &rows, 1, 4), 23);
    assert_eq!(index_at(&text, &rows, 1, 99), rows[1].end(), "past the row end clamps");
    for idx in 0..=text.len() {
        let (row, x) = position(&text, &rows, idx);
        let back = index_at(&text, &rows, row, x);
        assert!(
            back <= idx && idx - back <= rows[row].next() - rows[row].end(),
            "idx {idx} -> {back}"
        );
    }
}

#[test]
fn rows_always_tile_the_text_for_every_width() {
    let paragraph = format!(
        "{NOTES}. Escalate to https://example.com/oncall/escalation-policy-for-region-7 if it fails twice;{BREAK}\
         then page 山田太郎 and 佐藤花子 and note it in the incident log."
    );
    let text = chars(&paragraph);
    for width in [1, 2, 3, 5, 8, 14, 20, 33, 60, 200] {
        let rows = wrap(&text, width);
        assert_eq!(rows[0].start(), 0, "width {width}");
        for pair in rows.windows(2) {
            assert_eq!(pair[0].next(), pair[1].start(), "contiguous at width {width}");
        }
        assert_eq!(
            rows.last().map(WrapRow::next),
            Some(text.len()),
            "covers the text at width {width}"
        );
        for r in &rows {
            let shown = text_width(&text[r.start()..r.end()]);
            let limit = if r.broken() {
                width.saturating_sub(1).max(1)
            } else {
                width
            };
            assert!(
                shown <= limit || r.end() - r.start() == 1,
                "width {width}: row {r:?} shows {shown}"
            );
        }
    }
}
