// Marker for mcp-lint: #[cfg(test)]
//! Diagram blocks in Markdown are drawn as pictures; the file keeps the text.

mod fixtures;
mod helpers;

use fixtures::diagrams::SMALL;
use fixtures::keys::colon;
use fixtures::session::{open_session, open_session_with};

#[test]
fn the_block_is_drawn_instead_of_its_text_and_the_file_is_unchanged() {
    let s = open_session("flow.md", SMALL, 80, 30);
    assert!(s.h.content_contains("┌───┐"), "{}", s.h.screen_text());
    assert!(s.h.content_contains("hi") && s.h.content_contains("yo"));
    assert!(!s.h.content_contains("sequenceDiagram"), "the source is hidden");
    assert!(!s.h.content_contains("```mermaid"), "the fences are hidden");
    assert!(s.h.content_contains("# Title") && s.h.content_contains("after the diagram"));
    assert_eq!(s.on_disk(), SMALL, "drawing never touches the file");
}

#[test]
fn the_raw_setting_shows_the_text() {
    let s = open_session_with("flow.md", SMALL, 80, 30, |h| {
        h.state.settings_mut().editor_defaults_mut().set_md_diagrams(false);
    });
    assert!(s.h.content_contains("sequenceDiagram"), "{}", s.h.screen_text());
    assert!(!s.h.content_contains("┌───┐"));
}

#[test]
fn md_diagrams_switches_between_pictures_and_text() {
    let mut s = open_session("flow.md", SMALL, 80, 30);
    colon(&mut s.h, "md-diagrams raw");
    assert!(s.h.content_contains("sequenceDiagram") && !s.h.content_contains("┌───┐"));
    colon(&mut s.h, "md-diagrams rendered");
    assert!(s.h.content_contains("┌───┐") && !s.h.content_contains("sequenceDiagram"));
    colon(&mut s.h, "md-diagrams");
    assert!(s.h.content_contains("sequenceDiagram"), "no argument switches");
}

#[test]
fn only_markdown_files_have_diagrams() {
    let s = open_session("flow.txt", SMALL, 80, 30);
    assert!(s.h.content_contains("sequenceDiagram"), "{}", s.h.screen_text());
    assert!(!s.h.content_contains("┌───┐"));
}

#[test]
fn a_block_with_a_bad_line_is_still_drawn() {
    let doc = "```mermaid\nsequenceDiagram\nA->>B: ok\nwhat is this\n```\n";
    let s = open_session("flow.md", doc, 80, 30);
    assert!(s.h.content_contains("┌───┐"), "{}", s.h.screen_text());
}

#[test]
fn a_block_with_nothing_to_draw_stays_text() {
    let doc = "```mermaid\nsequenceDiagram\n```\n";
    let s = open_session("flow.md", doc, 80, 30);
    assert!(s.h.content_contains("sequenceDiagram"), "{}", s.h.screen_text());
}

#[test]
fn other_code_blocks_and_diagram_kinds_are_text() {
    let doc = "```rust\nfn main() {}\n```\n```mermaid\npie title Pets\n\"Dogs\" : 386\n```\n";
    let s = open_session("flow.md", doc, 80, 30);
    assert!(s.h.content_contains("fn main()") && s.h.content_contains("pie title Pets"));
}

#[test]
fn a_deps_block_is_drawn_as_a_dependency_graph() {
    let doc = "# Build\n```deps\napp: main.o util.o\n\tlink\nmain.o: main.c ; cc\n```\ndone\n";
    let s = open_session("build.md", doc, 80, 30);
    let screen = s.h.screen_text();
    assert!(
        s.h.content_contains("│ app │") && s.h.content_contains("│ main.c │"),
        "{screen}"
    );
    assert!(
        s.h.content_contains("▼ link") && s.h.content_contains("▼ cc"),
        "{screen}"
    );
    assert!(!s.h.content_contains("app: main.o"), "the rules are hidden: {screen}");
    assert_eq!(s.on_disk(), doc);
}

#[test]
fn a_mermaid_flowchart_is_drawn_with_its_shapes_and_labels() {
    let doc = "```mermaid\nflowchart TD\nA[Start] --> B{Ok?}\nB -->|yes| C(Done)\nB -->|no| A\n```\n";
    let s = open_session("flow.md", doc, 80, 60);
    let screen = s.h.screen_text();
    assert!(s.h.content_contains("Start") && s.h.content_contains("Ok?"), "{screen}");
    assert!(
        s.h.content_contains("╱") && s.h.content_contains("╭"),
        "decision and round shapes: {screen}"
    );
    assert!(
        s.h.content_contains("▼ yes") && s.h.content_contains("▲ no"),
        "{screen}"
    );
    assert!(!s.h.content_contains("flowchart TD"), "{screen}");
}

/// Display columns (terminal cells) of `ch` on screen row `y`.
fn columns_of(h: &helpers::TestHarness, y: u16, ch: char) -> Vec<u16> {
    let Some(buf) = h.backend.buffer() else {
        return Vec::new();
    };
    (0..buf.width()).filter(|&x| buf.cell(x, y).ch() == ch).collect()
}

#[test]
fn wide_characters_keep_boxes_aligned_on_screen() {
    let doc = "```deps\n应用: 主模块 ; 链接\n```\n";
    let s = open_session("wide.md", doc, 80, 30);
    let rows = fixtures::screen::screen_rows(&s.h);
    let top = rows
        .iter()
        .position(|r| r.contains("┌────────┐"))
        .unwrap_or_else(|| panic!("{rows:#?}"));
    let y = top as u16;
    let (tl, tr) = (columns_of(&s.h, y, '┌')[0], columns_of(&s.h, y, '┐')[0]);
    // The text row has the panel border and the gutter mark left of the box: look from the corner on.
    let sides: Vec<u16> = columns_of(&s.h, y + 1, '│').into_iter().filter(|&x| x >= tl).collect();
    assert_eq!(sides, [tl, tr], "both sides under their corners");
    assert!(
        columns_of(&s.h, y + 2, '┘').contains(&tr),
        "bottom right corner under the top right one"
    );
}

#[test]
fn er_and_class_diagrams_are_drawn() {
    let er = "```mermaid\nerDiagram\nCUSTOMER ||--o{ ORDER : places\n```\n";
    let class = "```mermaid\nclassDiagram\nAnimal <|-- Duck\nAnimal : +int age\n```\n";
    let doc = format!("{er}\n{class}");
    let s = open_session("model.md", &doc, 80, 60);
    let screen = s.h.screen_text();
    for part in ["│ CUSTOMER │", "0..* places", "│ +int age │", "△"] {
        assert!(s.h.content_contains(part), "{part}:\n{screen}");
    }
    assert!(
        !s.h.content_contains("erDiagram") && !s.h.content_contains("classDiagram"),
        "{screen}"
    );
}
