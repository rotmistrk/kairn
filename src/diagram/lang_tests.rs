// Marker for mcp-lint: #[cfg(test)]
use super::*;

fn texts(kind: Kind, body: &str, what: &str) -> Vec<String> {
    completions(kind, body)
        .into_iter()
        .filter(|(_, w)| *w == what)
        .map(|(t, _)| t)
        .collect()
}

#[test]
fn names_already_used_come_first_then_keywords_and_arrows() {
    let offers = completions(Kind::Sequence, "sequenceDiagram\nAlice->>Bob: hi");
    assert_eq!(offers[0], ("Alice".to_string(), "name"));
    assert_eq!(offers[1], ("Bob".to_string(), "name"));
    assert!(offers.contains(&("participant".to_string(), "keyword")));
    assert!(offers.contains(&("-->>".to_string(), "arrow")));
}

#[test]
fn every_kind_offers_its_own_words() {
    assert!(texts(Kind::Flow, "flowchart TD\nA-->B", "name") == ["A", "B"]);
    assert!(texts(Kind::Flow, "", "arrow").contains(&"-.->".to_string()));
    assert!(texts(Kind::Er, "erDiagram\nCUSTOMER ||--o{ ORDER : x", "arrow").contains(&"||--o{".to_string()));
    assert!(texts(Kind::Class, "classDiagram\nAnimal <|-- Duck", "name") == ["Animal", "Duck"]);
    assert!(texts(Kind::Deps { left_to_right: false }, "app: lib", "name") == ["app", "lib"]);
    assert!(texts(Kind::Deps { left_to_right: false }, "", "keyword").is_empty());
}

#[test]
fn half_typed_text_still_offers_what_parses() {
    assert_eq!(
        texts(Kind::Sequence, "sequenceDiagram\nAlice->>Bob: hi\nAl", "name"),
        ["Alice", "Bob"]
    );
}
