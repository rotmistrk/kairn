// Marker for mcp-lint: #[cfg(test)]
use super::*;

fn marks(line: &str) -> Option<(Mark, Mark, LineStyle)> {
    read(line).map(|r| (r.marks.0, r.marks.1, r.style))
}

#[test]
fn every_relation_kind() {
    use LineStyle::{Dotted, Solid};
    use Mark::{Arrow, Diamond, None as No, OpenDiamond, Triangle};
    assert_eq!(marks("A <|-- B"), Some((Triangle, No, Solid)));
    assert_eq!(marks("A --|> B"), Some((No, Triangle, Solid)));
    assert_eq!(marks("A *-- B"), Some((Diamond, No, Solid)));
    assert_eq!(marks("A o-- B"), Some((OpenDiamond, No, Solid)));
    assert_eq!(marks("A --> B"), Some((No, Arrow, Solid)));
    assert_eq!(marks("A -- B"), Some((No, No, Solid)));
    assert_eq!(marks("A ..> B"), Some((No, Arrow, Dotted)));
    assert_eq!(marks("A ..|> B"), Some((No, Triangle, Dotted)));
    assert_eq!(marks("A .. B"), Some((No, No, Dotted)));
}

#[test]
fn cardinalities_and_the_label() {
    let r = read("Customer \"1\" --> \"*\" Ticket : buys").unwrap_or_else(|| panic!("no relation"));
    assert_eq!(
        (r.left.as_str(), r.right.as_str(), r.label.as_str()),
        ("Customer", "Ticket", "buys")
    );
    assert_eq!(r.cards, ("1".to_string(), "*".to_string()));
}

#[test]
fn a_name_ending_in_o_is_not_an_aggregation() {
    let r = read("Foo --> Bar").unwrap_or_else(|| panic!("no relation"));
    assert_eq!((r.left.as_str(), r.marks.0), ("Foo", Mark::None));
}

#[test]
fn a_member_line_is_not_a_relation() {
    assert_eq!(read("Animal : +int age"), None);
    assert_eq!(read("class Animal {"), None);
}
