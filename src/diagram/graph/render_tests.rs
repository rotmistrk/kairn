// Marker for mcp-lint: #[cfg(test)]
//! Golden pictures of dependency graphs.

use super::render;
use crate::diagram::deps::parse::parse;
use crate::diagram::frames_check::assert_frames_whole;

fn picture(text: &str) -> String {
    render(parse(text).model()).to_text()
}

fn golden(rows: &[&str]) -> String {
    rows.join("\n")
}

#[test]
fn two_prerequisites_join_into_their_target_with_the_command_as_label() {
    let want = golden(&[
        "┌────────┐   ┌────────┐",
        "│ main.o │   │ util.o │",
        "└────┬───┘   └────┬───┘",
        "     │            │",
        "     └─────┬──────┘",
        "           ▼ link",
        "        ┌─────┐",
        "        │ app │",
        "        └─────┘",
    ]);
    assert_eq!(picture("app: main.o util.o\n\tlink"), want);
}

#[test]
fn a_fan_out_and_a_join_make_a_diamond() {
    let want = golden(&[
        "    ┌───┐",
        "    │ d │",
        "    └─┬─┘",
        "      │",
        "  ┌───┴───┐",
        "  ▼       ▼",
        "┌───┐   ┌───┐",
        "│ b │   │ c │",
        "└─┬─┘   └─┬─┘",
        "  │       │",
        "  └───┬───┘",
        "      ▼",
        "    ┌───┐",
        "    │ a │",
        "    └───┘",
    ]);
    assert_eq!(picture("a: b c\nb: d\nc: d"), want);
}

#[test]
fn a_long_arrow_passes_beside_the_row_it_skips() {
    let want = golden(&[
        "  ┌───┐",
        "  │ z │",
        "  └─┬─┘",
        "    │",
        "  ┌─┴───┐",
        "  ▼     │",
        "┌───┐   │",
        "│ y │   │",
        "└─┬─┘   │",
        "  │     │",
        "  └─┬───┘",
        "    ▼",
        "  ┌───┐",
        "  │ x │",
        "  └───┘",
    ]);
    assert_eq!(picture("x: y\ny: z\nx: z"), want);
}

#[test]
fn every_node_is_drawn_and_every_arrow_has_a_head() {
    let text = "app: a b c\na: core\nb: core util\nc: util\ncore: ; gen\nutil: x";
    let pic = picture(text);
    for name in ["app", "core", "util", "a", "b", "c", "x"] {
        assert!(pic.contains(&format!("│ {name} │")), "{name}:\n{pic}");
    }
    let targets_with_arrows = 5;
    assert_eq!(
        pic.matches('▼').count(),
        targets_with_arrows,
        "one head per target:\n{pic}"
    );
}

#[test]
fn a_long_label_is_cut() {
    let pic = picture("app: lib ; a very long command line here");
    assert!(pic.contains("a very long…"), "{pic}");
    assert!(!pic.contains("command"), "{pic}");
}

#[test]
fn drawing_is_deterministic_and_empty_text_draws_nothing() {
    let text = "a: b c d\nb: e\nc: e f\nd: f";
    assert_eq!(picture(text), picture(text));
    assert_eq!(picture(""), "");
}

#[test]
fn the_arrow_closing_a_cycle_goes_up_into_its_box_off_centre() {
    let want = golden(&[
        "┌───────┐",
        "│   a   │",
        "└───┬───┘",
        "    │  ▲",
        "  ┌─┘  └┐",
        "  ▼     │",
        "┌───┐   │",
        "│ c │   │",
        "└─┬─┘   │",
        "  │     │",
        "  └─┐  ┌┘",
        "    ▼  │",
        "┌──────┴┐",
        "│   b   │",
        "└───────┘",
    ]);
    assert_eq!(picture("a: b\nb: c\nc: a"), want);
}

fn flow(text: &str) -> String {
    render(crate::diagram::flow::parse::parse(text).model()).to_text()
}

#[test]
fn a_flowchart_with_a_decision_labelled_branches_and_a_loop_back() {
    let want = golden(&[
        "         ┌───────┐",
        "         │ Start │",
        "         └───┬───┘",
        "             │",
        "             ▼",
        "        ╱─────────╲",
        "        │   Ok?   │",
        "        ╲────┬────╱",
        "             │   ▲",
        "     ┌───────┴───┼───┐",
        "     │           └───┼────┐",
        "     ▼ yes           ▼ no │",
        " ╭──────╮     ┌───────────┴┐",
        " │ Done │     │   Fix it   │",
        " ╰──────╯     └────────────┘",
    ]);
    let text = "flowchart TD\nA[Start] --> B{Ok?}\nB -->|yes| C(Done)\nB -->|no| D[Fix it]\nD --> B";
    assert_eq!(flow(text), want);
}

#[test]
fn dotted_and_thick_arrows_keep_their_style_and_a_line_without_head_joins_the_box() {
    let pic = flow("flowchart TD\nA -.-> B\nA ==> C");
    assert!(pic.contains('┄') && pic.contains('━'), "{pic}");
    let plain = flow("flowchart TD\nA --- B");
    assert!(!plain.contains('▼'), "{plain}");
    assert!(plain.contains('┴'), "the line meets the box border: {plain}");
}

#[test]
fn an_er_diagram_writes_cardinalities_at_both_ends_and_lists_attributes() {
    let text = "erDiagram\nCUSTOMER ||--o{ ORDER : places\nCUSTOMER {\nstring name\nstring id PK\n}";
    let want = golden(&[
        "     ┌──────────────┐",
        "     │   CUSTOMER   │",
        "     ├──────────────┤",
        "     │ string name  │",
        "     │ string id PK │",
        "     └───────┬──────┘",
        "             │ 1",
        "             │ 0..* places",
        "         ┌───┴───┐",
        "         │ ORDER │",
        "         └───────┘",
    ]);
    assert_eq!(render(crate::diagram::er::parse::parse(text).model()).to_text(), want);
}

#[test]
fn class_relations_share_a_mark_per_kind_and_keep_their_cardinalities() {
    let text = "classDiagram\nAnimal <|-- Duck\nAnimal <|-- Fish\nAnimal : +int age\nAnimal : +mate()\n\
                Duck : +swim()\nAnimal \"1\" *-- \"4\" Leg : has";
    let want = golden(&[
        "              ┌──────────┐",
        "              │  Animal  │",
        "              ├──────────┤",
        "              │ +int age │",
        "              ├──────────┤",
        "              │ +mate()  │",
        "              └──────────┘",
        "                △      ◆ 1",
        "     ┌──────────┴─┐    └────────┐",
        "     │            │             │ 4 has",
        "┌────┴────┐   ┌───┴──┐       ┌──┴──┐",
        "│  Duck   │   │ Fish │       │ Leg │",
        "├─────────┤   └──────┘       └─────┘",
        "│ +swim() │",
        "└─────────┘",
    ]);
    assert_eq!(
        render(crate::diagram::class::parse::parse(text).model()).to_text(),
        want
    );
}

#[test]
fn a_subgraph_is_framed_with_its_title_where_no_arrow_crosses() {
    let text = [
        "flowchart TD",
        "A[Client] --> B",
        "subgraph back [Back end]",
        "B[API] --> C[(DB)]",
    ]
    .join("\n")
        + "\nB --> D[Cache]\nend\nA --> E[CDN]";
    let want = golden(&[
        "┌────────┐",
        "│ Client │",
        "└────┬───┘",
        "     │",
        "    ┌┴─────────────────┐",
        "    │        ┌─────────│──────────┐",
        "    ▼        │         ▼          │",
        " ┌─────┐     │      ┌─────┐       │",
        " │ CDN │     │      │ API │       │",
        " └─────┘     │      └──┬──┘       │",
        "             │         │          │",
        "             │    ┌────┴────┐     │",
        "             │    ▼         ▼     │",
        "             │ ┌────┐   ┌───────┐ │",
        "             │ │ DB │   │ Cache │ │",
        "             │ └────┘   └───────┘ │",
        "             └─ Back end ─────────┘",
    ]);
    assert_eq!(flow(&text), want);
}

#[test]
fn two_subgraphs_sit_side_by_side_and_an_arrow_crosses_their_frames() {
    let pic = flow("flowchart TD\nsubgraph one\nA --> B\nend\nsubgraph two\nC --> D\nend\nB --> D");
    let first = pic.lines().next().unwrap_or("");
    assert_eq!(first, "┌─ one ─┐   ┌─ two ─┐", "{pic}");
    assert!(
        pic.contains("└───│───┘"),
        "the arrow from B leaves through the frame line:\n{pic}"
    );
    let framed = crate::diagram::flow::parse::parse("flowchart TD\nsubgraph one\nA --> B\nend");
    assert_frames_whole(&render(framed.model()));
}
