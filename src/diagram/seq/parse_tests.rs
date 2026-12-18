// Marker for mcp-lint: #[cfg(test)]
use super::*;
use crate::diagram::diagnostic::Severity;
use crate::diagram::seq::message::{Head, LineKind};
use crate::diagram::seq::model::Event;
use crate::diagram::seq::note::NotePlace;

fn ids(p: &Parsed<SequenceModel>) -> Vec<String> {
    p.model().participants().iter().map(|x| x.id().to_string()).collect()
}

#[test]
fn participants_appear_in_the_order_they_are_declared_or_used() {
    let p = parse("sequenceDiagram\nB->>A: x\nparticipant C\nA->>C: y");
    assert_eq!(ids(&p), ["B", "A", "C"]);
    assert!(p.diagnostics().is_empty(), "{:?}", p.diagnostics());
}

#[test]
fn a_declaration_sets_the_label_and_actor_flag() {
    let p = parse("sequenceDiagram\nactor U as User\nparticipant S as Server\nU->>S: go");
    let people = p.model().participants();
    assert_eq!((people[0].label(), people[0].is_actor()), ("User", true));
    assert_eq!((people[1].label(), people[1].is_actor()), ("Server", false));
}

#[test]
fn every_arrow_form_is_read() {
    let forms = [
        ("->>", LineKind::Solid, Head::Arrow),
        ("-->>", LineKind::Dotted, Head::Arrow),
        ("->", LineKind::Solid, Head::None),
        ("-->", LineKind::Dotted, Head::None),
        ("-x", LineKind::Solid, Head::Cross),
        ("--x", LineKind::Dotted, Head::Cross),
        ("-)", LineKind::Solid, Head::Open),
        ("--)", LineKind::Dotted, Head::Open),
    ];
    for (arrow, line, head) in forms {
        let p = parse(&format!("sequenceDiagram\nA{arrow}B: t"));
        let Some(Event::Message(m)) = p.model().events().first() else {
            panic!("{arrow}: no message; {:?}", p.diagnostics());
        };
        assert_eq!((m.line(), m.head(), m.text()), (line, head, "t"), "{arrow}");
        assert_eq!((m.from(), m.to()), (0, 1), "{arrow}");
    }
}

#[test]
fn a_colon_in_the_text_stays_in_the_text() {
    let p = parse("sequenceDiagram\nA->>B: time: 12:30");
    let Some(Event::Message(m)) = p.model().events().first() else {
        panic!("no message");
    };
    assert_eq!(m.text(), "time: 12:30");
}

#[test]
fn notes_over_one_two_and_beside() {
    let p =
        parse("sequenceDiagram\nA->>B: x\nNote over B,A: t1\nNote over A: t2\nNote left of A: t3\nNote right of B: t4");
    let places: Vec<NotePlace> = p
        .model()
        .events()
        .iter()
        .filter_map(|e| match e {
            Event::Note(n) => Some(n.place()),
            Event::Message(_) => None,
        })
        .collect();
    assert_eq!(
        places,
        [
            NotePlace::Over(0, 1),
            NotePlace::Over(0, 0),
            NotePlace::LeftOf(0),
            NotePlace::RightOf(1)
        ]
    );
}

#[test]
fn ignored_keywords_warn_and_the_rest_is_still_read() {
    let p = parse("sequenceDiagram\nloop every minute\nA->>B: x\nend");
    assert_eq!(p.model().events().len(), 1);
    let warnings: Vec<&str> = p.diagnostics().iter().map(|d| d.message()).collect();
    assert_eq!(warnings.len(), 2, "{warnings:?}");
    assert!(p.diagnostics().iter().all(|d| d.severity() == Severity::Warning));
    assert!(!p.has_errors());
}

#[test]
fn a_line_that_is_nothing_is_an_error_with_its_place() {
    let p = parse("sequenceDiagram\nA->>B: x\n  what is this\nB->>A: y");
    assert_eq!(p.model().events().len(), 2, "the good lines are kept");
    let errors: Vec<_> = p
        .diagnostics()
        .iter()
        .filter(|d| d.severity() == Severity::Error)
        .collect();
    assert_eq!(errors.len(), 1);
    assert_eq!((errors[0].line(), errors[0].start(), errors[0].end()), (2, 2, 14));
}

#[test]
fn a_missing_header_is_an_error_but_the_diagram_is_still_read() {
    let p = parse("A->>B: x");
    assert!(p.has_errors());
    assert_eq!(p.model().events().len(), 1);
}

#[test]
fn half_typed_lines_do_not_stop_the_parse() {
    for text in [
        "sequenceDiagram\nA->>",
        "sequenceDiagram\nA->>B",
        "sequenceDiagram\nNote over",
        "sequenceDiagram\nparticipant",
        "sequenceDiagram\n->>B: x",
    ] {
        let p = parse(text);
        assert!(
            p.has_errors() || !p.diagnostics().is_empty(),
            "{text:?} was accepted silently"
        );
    }
}

#[test]
fn a_message_without_text_warns() {
    let p = parse("sequenceDiagram\nA->>B");
    assert_eq!(p.model().events().len(), 1);
    assert!(p.diagnostics().iter().any(|d| d.message().contains("no text")));
}

#[test]
fn comments_and_blank_lines_are_skipped() {
    let p = parse("%% a comment\nsequenceDiagram\n\n%% another\nA->>B: x\n");
    assert!(p.diagnostics().is_empty(), "{:?}", p.diagnostics());
    assert_eq!(p.model().events().len(), 1);
}

#[test]
fn spans_mark_names_arrows_labels_and_keywords() {
    use crate::diagram::span::TokenRole::{Arrow, Keyword, Label, Name};
    let p = parse("sequenceDiagram\n  Alice->>Bob: hi");
    let on_line: Vec<_> = p
        .spans()
        .iter()
        .filter(|s| s.line() == 1)
        .map(|s| (s.start(), s.end(), s.role()))
        .collect();
    assert!(on_line.contains(&(2, 7, Name)), "{on_line:?}");
    assert!(on_line.contains(&(7, 10, Arrow)), "{on_line:?}");
    assert!(on_line.contains(&(10, 13, Name)), "{on_line:?}");
    assert!(on_line.contains(&(15, 17, Label)), "{on_line:?}");
    assert!(p.spans().iter().any(|s| s.line() == 0 && s.role() == Keyword));
}
