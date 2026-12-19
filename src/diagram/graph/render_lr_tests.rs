// Marker for mcp-lint: #[cfg(test)]
//! Golden pictures of graphs drawn left to right.

use super::render_lr;
use crate::diagram::deps::parse::parse;
use crate::diagram::flow::parse::parse as flow;

fn picture(text: &str) -> String {
    render_lr(parse(text).model()).to_text()
}

#[test]
fn an_arrow_runs_right_with_its_label_above() {
    let want = [
        "┌─────┐  link   ┌─────┐",
        "│ lib ├────────▶│ app │",
        "└─────┘         └─────┘",
    ]
    .join("\n");
    assert_eq!(picture("app: lib\n\tlink"), want);
}

#[test]
fn arrows_from_two_columns_join_and_a_long_one_passes_by() {
    let want = [
        "┌────────┐",
        "│ util.o ├───────────────────┐",
        "└────────┘                   │ link   ┌─────┐",
        "             cc   ┌────────┐ ├───────▶│ app │",
        "┌────────┐ ┌─────▶│ main.o ├─┘        └─────┘",
        "│ main.c ├─┘      └────────┘",
        "└────────┘",
    ]
    .join("\n");
    assert_eq!(picture("app: main.o util.o\n\tlink\nmain.o: main.c ; cc"), want);
}

#[test]
fn the_arrow_closing_a_cycle_goes_back_left_below_the_middle_row() {
    let want = [
        "┌───┐       ┌───┐       ┌───┐",
        "│   │ ┌────▶│ c ├─┐     │   │",
        "│ a ├─┘     └───┘ └────▶│ b │",
        "│   │◀─┐           ┌────┤   │",
        "└───┘  └───────────┘    └───┘",
    ]
    .join("\n");
    assert_eq!(picture("a: b\nb: c\nc: a"), want);
}

#[test]
fn a_flowchart_lr_keeps_its_shapes_and_labels() {
    let text = "flowchart LR\nA[Start] --> B{Ok?}\nB -->|yes| C(Done)\nB -->|no| D[Fix it]\nD --> B";
    let pic = render_lr(flow(text).model()).to_text();
    let parts = ["Start ├────▶│ Ok?", "yes", " no ", "╭─", "│ Fix it │", "◀"];
    for part in parts {
        assert!(pic.contains(part), "{part:?}:\n{pic}");
    }
}

#[test]
fn nothing_to_draw_draws_nothing() {
    assert_eq!(picture(""), "");
}

#[test]
fn a_class_diagram_left_to_right_joins_boxes_at_their_label_row_and_avoids_separators() {
    let text = "classDiagram\ndirection LR\nAnimal <|-- Duck\nAnimal <|-- Fish\nAnimal : +int age\n\
                Animal : +mate()\nDuck : +swim()\nAnimal \"1\" *-- \"4\" Leg : has";
    let want = [
        "                           ┌─────────┐",
        "                ┌──────────┤  Duck   │",
        "                │          ├─────────┤",
        "┌──────────┐    │          │ +swim() │",
        "│  Animal  │◁───┤          └─────────┘",
        "├──────────┤    │",
        "│ +int age │    │          ┌──────┐",
        "├──────────┤    └──────────┤ Fish │",
        "│ +mate()  │◆─1──┐         └──────┘",
        "└──────────┘     │",
        "                 │ 4 has   ┌─────┐",
        "                 └─────────┤ Leg │",
        "                           └─────┘",
    ]
    .join("\n");
    assert_eq!(
        render_lr(crate::diagram::class::parse::parse(text).model()).to_text(),
        want
    );
}

#[test]
fn subgraphs_left_to_right_keep_a_blank_between_frame_and_lines() {
    let text = "flowchart LR\nsubgraph one\nA --> B\nend\nsubgraph two\nC --> D\nend\nB --> D";
    let want = [
        "┌─ one ───────────┐",
        "│                 │",
        "│ ┌───┐     ┌───┐ │",
        "│ │ A ├────▶│ B ├───┐",
        "│ └───┘     └───┘ │ │",
        "│                 │ │",
        "└─────────────────┘ │",
        "                    │",
        "┌─ two ─────────────│──────────┐",
        "│                   │          │",
        "│ ┌───┐             │    ┌───┐ │",
        "│ │ C ├─────────────┴───▶│ D │ │",
        "│ └───┘                  └───┘ │",
        "│                              │",
        "└──────────────────────────────┘",
    ]
    .join("\n");
    assert_eq!(render_lr(flow(text).model()).to_text(), want);
}
