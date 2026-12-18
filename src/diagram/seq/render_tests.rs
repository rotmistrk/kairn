// Marker for mcp-lint: #[cfg(test)]
//! Golden pictures: the expected canvas, as text.

use super::render;
use crate::diagram::seq::parse::parse;

fn picture(text: &str) -> String {
    render(parse(text).model()).to_text()
}

#[test]
fn a_message_and_its_reply() {
    let want = [
        " ┌───┐ ┌───┐",
        " │ A │ │ B │",
        " └───┘ └───┘",
        "   ┆     ┆",
        "   ┆ hi  ┆",
        "   ├────▶┤",
        "   ┆ yo  ┆",
        "   ├◀┄┄┄┄┤",
        "   ┆     ┆",
        " ┌───┐ ┌───┐",
        " │ A │ │ B │",
        " └───┘ └───┘",
    ]
    .join("\n");
    assert_eq!(picture("sequenceDiagram\nA->>B: hi\nB-->>A: yo"), want);
}

#[test]
fn a_message_to_oneself_loops_to_the_right_and_an_actor_has_round_corners() {
    let want = [
        " ╭───╮",
        " │ U │",
        " ╰───╯",
        "   ┆",
        "   ├──┐",
        "   ┆  │ think",
        "   ┤◀─┘",
        "   ┆",
        " ╭───╮",
        " │ U │",
        " ╰───╯",
    ]
    .join("\n");
    assert_eq!(picture("sequenceDiagram\nactor U\nU->>U: think"), want);
}

#[test]
fn notes_sit_left_over_and_right_of_lanes() {
    let want = [
        "     ┌───┐      ┌───┐",
        "     │ A │      │ B │",
        "     └───┘      └───┘",
        "       ┆          ┆",
        " ┌───┐ ┆          ┆",
        " │ L │ ┆          ┆",
        " └───┘ ┆          ┆",
        "    ┌─────┐       ┆",
        "    │ one │       ┆",
        "    └─────┘       ┆",
        "     ┌──────────────┐",
        "     │ both of them │",
        "     └──────────────┘",
        "       ┆          ┆ ┌───┐",
        "       ┆          ┆ │ R │",
        "       ┆          ┆ └───┘",
        "       ┆          ┆",
        "     ┌───┐      ┌───┐",
        "     │ A │      │ B │",
        "     └───┘      └───┘",
    ]
    .join("\n");
    let text = "sequenceDiagram\nparticipant A\nparticipant B\nNote left of A: L\nNote over A: one\n\
                Note over A,B: both of them\nNote right of B: R";
    assert_eq!(picture(text), want);
}

#[test]
fn wide_characters_count_two_cells() {
    let want = [
        " ┌───┐  ┌───┐",
        " │ A │  │ B │",
        " └───┘  └───┘",
        "   ┆      ┆",
        "   ┆ 你好 ┆",
        "   ├─────▶┤",
        "   ┆  no  ┆",
        "   ├✕─────┤",
        "   ┆      ┆",
        " ┌───┐  ┌───┐",
        " │ A │  │ B │",
        " └───┘  └───┘",
    ]
    .join("\n");
    assert_eq!(picture("sequenceDiagram\nA->>B: 你好\nB-xA: no"), want);
}

#[test]
fn a_label_on_a_message_across_a_lane_widens_the_gap() {
    let text = "sequenceDiagram\nparticipant A\nparticipant B\nparticipant C\nA->>C: a long label here";
    let pic = picture(text);
    let line = pic.lines().find(|l| l.contains('▶')).unwrap_or("");
    assert!(line.contains('┤'), "{pic}");
    assert!(pic.contains("a long label here"), "{pic}");
}

#[test]
fn an_empty_diagram_draws_nothing() {
    assert_eq!(picture("sequenceDiagram\n"), "");
    assert_eq!(picture(""), "");
}

#[test]
fn drawing_is_deterministic() {
    let text = "sequenceDiagram\nA->>B: x\nNote over A,B: n\nB-->>A: y";
    assert_eq!(picture(text), picture(text));
}
