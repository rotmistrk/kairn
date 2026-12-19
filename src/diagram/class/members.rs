//! Class members: `+int age` is an attribute, `+mate() bool` a method.

/// Compartment of a member: 0 attributes, 1 methods.
pub fn compartment(member: &str) -> usize {
    usize::from(member.contains('('))
}

/// `List~int~` as `List<int>`; nested `List~List~int~~` too. A `~` before a
/// letter or digit opens, any other `~` closes.
pub fn generic(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c != '~' {
            out.push(c);
            continue;
        }
        let opens = chars.get(i + 1).is_some_and(|n| n.is_alphanumeric());
        out.push(if opens {
            '<'
        } else {
            '>'
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn methods_have_parentheses() {
        assert_eq!(compartment("+int age"), 0);
        assert_eq!(compartment("+mate() bool"), 1);
    }

    #[test]
    fn generics_get_angle_brackets() {
        assert_eq!(generic("List~int~"), "List<int>");
        assert_eq!(generic("List~List~int~~"), "List<List<int>>");
        assert_eq!(generic("Map~K, List~V~~"), "Map<K, List<V>>");
        assert_eq!(generic("Plain"), "Plain");
    }
}
