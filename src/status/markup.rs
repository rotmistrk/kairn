//! The `~` highlight markup of status bar labels: `~F1~:Help` draws "F1"
//! highlighted; `~~` is a literal `~`.

use txv_core::prelude::display_width;

/// The characters of `text`, each with true when it is highlighted.
pub fn markup(text: &str) -> Vec<(char, bool)> {
    let mut out = Vec::new();
    let mut highlight = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '~' && chars.peek() != Some(&'~') {
            highlight = !highlight;
            continue;
        }
        if ch == '~' {
            chars.next();
        }
        out.push((ch, highlight));
    }
    out
}

/// `text` without its markup.
pub fn plain_text(text: &str) -> String {
    markup(text).into_iter().map(|(c, _)| c).collect()
}

/// Columns `text` takes on screen, markup left out.
pub fn plain_width(text: &str) -> usize {
    usize::from(display_width(&plain_text(text), 1))
}

#[cfg(test)]
mod tests {
    use super::{markup, plain_text};

    #[test]
    fn tildes_mark_the_highlight() {
        let shown: Vec<bool> = markup("~F1~:H").into_iter().map(|(_, h)| h).collect();
        assert_eq!(shown, vec![true, true, false, false]);
    }

    #[test]
    fn double_tilde_is_a_tilde() {
        assert_eq!(plain_text("a~~b"), "a~b");
    }
}
