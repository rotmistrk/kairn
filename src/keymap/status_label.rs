//! Status bar label templates: `%k` the keys, `%c` the command, `%%` a `%`.
//! The `~` highlight markup is left for the status bar to draw.

/// `template` with its placeholders filled in. An unknown `%x` is kept
/// as it is, so a typo shows on the bar.
pub fn expand_label(template: &str, keys: &str, command: &str) -> String {
    let mut out = String::new();
    let mut chars = template.chars();
    while let Some(ch) = chars.next() {
        if ch != '%' {
            out.push(ch);
            continue;
        }
        match chars.next() {
            Some('k') => out.push_str(&escape_markup(keys)),
            Some('c') => out.push_str(&escape_markup(command)),
            Some('%') => out.push('%'),
            Some(other) => {
                out.push('%');
                out.push(other);
            }
            None => out.push('%'),
        }
    }
    out
}

/// A `~` in a key or command name is text, not markup: `~~`.
fn escape_markup(text: &str) -> String {
    text.replace('~', "~~")
}

#[cfg(test)]
mod tests {
    use super::expand_label;

    #[test]
    fn fills_keys_and_command() {
        assert_eq!(expand_label("~%k~:%c", "C-w o", "close-other"), "~C-w o~:close-other");
    }

    #[test]
    fn percent_and_unknown_placeholders_stay() {
        assert_eq!(expand_label("%% %x %", "k", "c"), "% %x %");
    }

    #[test]
    fn tilde_in_a_key_is_escaped() {
        assert_eq!(expand_label("~%k~", "~", "c"), "~~~~");
    }
}
