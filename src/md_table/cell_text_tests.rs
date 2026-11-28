// Marker for mcp-lint: #[cfg(test)]
use super::*;

fn drawn(raw: &str) -> String {
    CellText::parse(raw).chars().iter().collect()
}

#[test]
fn plain_text_is_drawn_as_written() {
    assert_eq!(
        drawn("rolling restart of the canary pool"),
        "rolling restart of the canary pool"
    );
    let t = CellText::parse("canary");
    assert_eq!((t.drawn_index(0), t.drawn_index(3), t.drawn_index(6)), (0, 3, 6));
    assert_eq!((t.raw_offset(0), t.raw_offset(3), t.raw_offset(6)), (0, 3, 6));
}

#[test]
fn escaped_pipes_are_drawn_as_pipes() {
    assert_eq!(drawn(r"a \| b"), "a | b");
    let t = CellText::parse(r"a \| b");
    // Both the backslash and the pipe land on the drawn pipe.
    assert_eq!((t.drawn_index(2), t.drawn_index(3), t.drawn_index(4)), (2, 2, 3));
    assert_eq!(t.raw_offset(2), 2, "a cursor put on the pipe goes before the escape");
    assert_eq!(t.raw_offset(3), 4);
    assert_eq!(t.raw_offset(5), 6, "past the end is the end");
}

#[test]
fn br_tags_become_breaks() {
    for tag in ["<br>", "<br/>", "<br />"] {
        let raw = format!("first{tag}second");
        let t = CellText::parse(&raw);
        let want: Vec<char> = format!("first{BREAK}second").chars().collect();
        assert_eq!(t.chars(), want.as_slice(), "{tag}");
        // Every character of the tag stands for the one break.
        assert_eq!(t.drawn_index(5), 5, "{tag}");
        assert_eq!(t.drawn_index(5 + tag.len() - 1), 5, "{tag}");
        assert_eq!(t.drawn_index(5 + tag.len()), 6, "{tag}: the next word");
        assert_eq!(t.raw_offset(6), 5 + tag.len(), "{tag}");
    }
}

#[test]
fn look_alikes_are_plain_text() {
    assert_eq!(drawn("a < b and c > d"), "a < b and c > d");
    assert_eq!(drawn("<brother>"), "<brother>");
    assert_eq!(drawn(r"back\slash"), r"back\slash");
}

#[test]
fn multi_byte_text_is_counted_in_characters() {
    let t = CellText::parse("你好 \\| ✅");
    assert_eq!(t.chars().len(), 6);
    assert_eq!(t.drawn_index(6), 5, "the ✅");
    assert_eq!(t.raw_offset(5), 6);
}

#[test]
fn empty_cell() {
    let t = CellText::parse("");
    assert!(t.chars().is_empty());
    assert_eq!((t.drawn_index(0), t.drawn_index(9), t.raw_offset(0)), (0, 0, 0));
}
