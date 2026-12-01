// Marker for mcp-lint: #[cfg(test)]
use super::cell_words::{word_move, WordMotion};

fn table() -> Vec<String> {
    [
        "| step | what happens                    | owner   |",
        "| ---: | ------------------------------- | ------- |",
        "|    1 | Drain the canary, then shift 5% | sre     |",
        "|    2 | Compare p99 latency             | payment |",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

fn col_of(line: &str, needle: &str) -> usize {
    line.find(needle).map_or(0, |b| line[..b].chars().count())
}

#[test]
fn w_goes_word_by_word_inside_a_cell_then_to_the_next_cell() {
    let t = table();
    let drain = col_of(&t[2], "Drain");
    let the = col_of(&t[2], "the");
    assert_eq!(word_move(&t, 2, drain, WordMotion::Start), Some((2, the)));
    let shift = col_of(&t[2], "shift");
    let five = col_of(&t[2], "5%");
    assert_eq!(word_move(&t, 2, shift, WordMotion::Start), Some((2, five)));
    assert_eq!(
        word_move(&t, 2, five, WordMotion::Start),
        Some((2, col_of(&t[2], "%"))),
        "5 and % are two words"
    );
    assert_eq!(
        word_move(&t, 2, col_of(&t[2], "%"), WordMotion::Start),
        Some((2, col_of(&t[2], "sre")))
    );
}

#[test]
fn w_punctuation_is_its_own_word() {
    let t = table();
    let canary = col_of(&t[2], "canary");
    assert_eq!(
        word_move(&t, 2, canary, WordMotion::Start),
        Some((2, col_of(&t[2], ",")))
    );
}

#[test]
fn w_from_the_last_word_of_a_row_goes_to_the_next_row_and_skips_the_delimiter() {
    let t = table();
    assert_eq!(
        word_move(&t, 0, col_of(&t[0], "owner"), WordMotion::Start),
        Some((2, col_of(&t[2], "1")))
    );
    assert_eq!(
        word_move(&t, 2, col_of(&t[2], "sre"), WordMotion::Start),
        Some((3, col_of(&t[3], "2")))
    );
    assert_eq!(word_move(&t, 3, col_of(&t[3], "payment"), WordMotion::Start), None);
}

#[test]
fn b_goes_back_over_words_cells_and_rows() {
    let t = table();
    let canary = col_of(&t[2], "canary");
    assert_eq!(
        word_move(&t, 2, canary, WordMotion::Back),
        Some((2, col_of(&t[2], "the")))
    );
    assert_eq!(
        word_move(&t, 2, col_of(&t[2], "Drain"), WordMotion::Back),
        Some((2, col_of(&t[2], "1")))
    );
    assert_eq!(
        word_move(&t, 2, col_of(&t[2], "sre"), WordMotion::Back),
        Some((2, col_of(&t[2], "%")))
    );
    assert_eq!(
        word_move(&t, 2, col_of(&t[2], "1"), WordMotion::Back),
        Some((0, col_of(&t[0], "owner")))
    );
    assert_eq!(word_move(&t, 0, col_of(&t[0], "step"), WordMotion::Back), None);
}

#[test]
fn b_from_inside_a_word_goes_to_its_start() {
    let t = table();
    assert_eq!(
        word_move(&t, 2, col_of(&t[2], "canary") + 3, WordMotion::Back),
        Some((2, col_of(&t[2], "canary")))
    );
}

#[test]
fn e_goes_to_the_last_character_of_words() {
    let t = table();
    let drain = col_of(&t[2], "Drain");
    assert_eq!(word_move(&t, 2, drain, WordMotion::End), Some((2, drain + 4)));
    assert_eq!(
        word_move(&t, 2, drain + 4, WordMotion::End),
        Some((2, col_of(&t[2], "the") + 2))
    );
    let last_in_cell = col_of(&t[2], "%");
    assert_eq!(
        word_move(&t, 2, last_in_cell, WordMotion::End),
        Some((2, col_of(&t[2], "sre") + 2))
    );
}

#[test]
fn an_empty_cell_is_a_stop() {
    let t: Vec<String> = ["| a | b |", "|---|---|", "| x |   |", "| y | z |"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let (line, col) = word_move(&t, 2, 2, WordMotion::Start).expect("moves on");
    assert_eq!(line, 2, "stops in the empty cell of the same row");
    assert!(col >= 4, "{col}");
}
