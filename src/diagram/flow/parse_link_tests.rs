// Marker for mcp-lint: #[cfg(test)]
use super::*;

fn link(text: &str) -> Option<(LineStyle, bool, String, String)> {
    let mut cur = Cursor::new(text, 0);
    let l = parse_link(&mut cur)?;
    Some((l.style, l.head, l.label, cur.rest()))
}

fn ok(style: LineStyle, head: bool, label: &str, rest: &str) -> Option<(LineStyle, bool, String, String)> {
    Some((style, head, label.to_string(), rest.to_string()))
}

#[test]
fn every_arrow_form_is_read_and_the_rest_left() {
    use LineStyle::{Dotted, Solid, Thick};
    assert_eq!(link("--> B"), ok(Solid, true, "", " B"));
    assert_eq!(link("---B"), ok(Solid, false, "", "B"));
    assert_eq!(link("---->B"), ok(Solid, true, "", "B"));
    assert_eq!(link("--x B"), ok(Solid, true, "", " B"));
    assert_eq!(link("-.->B"), ok(Dotted, true, "", "B"));
    assert_eq!(link("-.-B"), ok(Dotted, false, "", "B"));
    assert_eq!(link("==>B"), ok(Thick, true, "", "B"));
    assert_eq!(link("===B"), ok(Thick, false, "", "B"));
}

#[test]
fn labels_inside_or_after_the_arrow() {
    use LineStyle::{Dotted, Solid, Thick};
    assert_eq!(link("-->|yes| B"), ok(Solid, true, "yes", " B"));
    assert_eq!(link("-- no way --> B"), ok(Solid, true, "no way", " B"));
    assert_eq!(link("-. maybe .-> B"), ok(Dotted, true, "maybe", " B"));
    assert_eq!(link("== sure ==> B"), ok(Thick, true, "sure", " B"));
    assert_eq!(link("--- |plain| B"), ok(Solid, false, "plain", " B"));
}

#[test]
fn an_unclosed_pipe_is_not_a_label() {
    assert_eq!(link("-->|oops B"), ok(LineStyle::Solid, true, "", "|oops B"));
}

#[test]
fn no_arrow_here() {
    assert_eq!(link("B"), None);
    assert_eq!(link("- B"), None);
}
