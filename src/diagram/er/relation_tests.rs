// Marker for mcp-lint: #[cfg(test)]
use super::*;

#[test]
fn a_relationship_has_both_ends_and_a_label() {
    let r = read("CUSTOMER ||--o{ ORDER : places").unwrap_or_else(|| panic!("no relation"));
    assert_eq!(
        (r.left.as_str(), r.right.as_str(), r.label.as_str()),
        ("CUSTOMER", "ORDER", "places")
    );
    assert_eq!(r.cards, ("1".to_string(), "0..*".to_string()));
    assert_eq!(r.style, LineStyle::Solid);
    assert_eq!(r.op, (9, 15));
}

#[test]
fn every_cardinality_and_the_dotted_line() {
    let cards = |op: &str| read(&format!("A {op} B : x")).map(|r| (r.cards.0, r.cards.1, r.style));
    assert_eq!(cards("|o..o|"), Some(("0..1".into(), "0..1".into(), LineStyle::Dotted)));
    assert_eq!(cards("}|--|{"), Some(("1..*".into(), "1..*".into(), LineStyle::Solid)));
    assert_eq!(cards("}o--||"), Some(("0..*".into(), "1".into(), LineStyle::Solid)));
}

#[test]
fn quoted_names_and_labels_lose_their_quotes() {
    let r = read("\"LINE ITEM\" }|--|| ORDER : \"belongs to\"").unwrap_or_else(|| panic!("no relation"));
    assert_eq!((r.left.as_str(), r.label.as_str()), ("LINE ITEM", "belongs to"));
}

#[test]
fn a_line_without_an_operator_is_not_a_relationship() {
    assert_eq!(read("CUSTOMER {"), None);
    assert_eq!(read("A --> B"), None);
}
