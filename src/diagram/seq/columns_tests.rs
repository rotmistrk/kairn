// Marker for mcp-lint: #[cfg(test)]
use super::*;
use crate::diagram::seq::parse::parse;

fn xs(text: &str) -> Vec<usize> {
    centers(parse(text).model())
}

#[test]
fn lanes_are_in_order_with_room_for_their_boxes() {
    let c = xs("sequenceDiagram\nparticipant A as Alice\nparticipant B as Bob\nparticipant C");
    assert_eq!(c.len(), 3);
    assert!(c[0] < c[1] && c[1] < c[2], "{c:?}");
    assert!(c[1] - c[0] >= 5 + 2, "Alice and Bob boxes do not touch: {c:?}");
}

#[test]
fn a_long_message_pushes_its_ends_apart() {
    let short = xs("sequenceDiagram\nA->>B: x");
    let long = xs("sequenceDiagram\nA->>B: a much longer message");
    assert!(long[1] - long[0] > short[1] - short[0]);
    assert!(long[1] - long[0] >= "a much longer message".len() + 3);
}

#[test]
fn a_message_across_lanes_spans_the_distance_in_total() {
    let c = xs("sequenceDiagram\nparticipant A\nparticipant B\nparticipant C\nA->>C: twenty characters!!!");
    assert!(c[2] - c[0] >= 20 + 3, "{c:?}");
}

#[test]
fn a_note_to_the_left_of_the_first_lane_makes_room() {
    let plain = xs("sequenceDiagram\nA->>B: x");
    let noted = xs("sequenceDiagram\nA->>B: x\nNote left of A: some text");
    assert!(noted[0] > plain[0]);
}

#[test]
fn no_lanes_no_columns() {
    assert!(xs("sequenceDiagram").is_empty());
}
