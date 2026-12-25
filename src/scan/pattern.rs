//! A root-path pattern: `~` is home, `*` one segment, `**` any number.

use super::glob::{glob_match, literal_chars};

/// Selects the roots a rule applies to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    text: String,
    segments: Vec<String>,
}

impl Pattern {
    /// Parses `text`; `~` expands to `home`. A pattern that does not start
    /// with `/` or `~` matches at any depth (`*` alone matches everywhere).
    pub fn parse(text: &str, home: &str) -> Pattern {
        let expanded = match text.strip_prefix('~') {
            Some(rest) => format!("{}{}", home.trim_end_matches('/'), rest),
            None => text.to_string(),
        };
        let mut segments = split(&expanded);
        if !expanded.starts_with('/') {
            segments.insert(0, "**".to_string());
        }
        if segments.as_slice() == ["**", "*"] {
            segments.remove(1);
        }
        Pattern {
            text: text.to_string(),
            segments,
        }
    }

    /// The pattern as the user wrote it.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Specificity: how many non-wildcard characters the pattern has.
    pub fn literal_len(&self) -> usize {
        self.segments.iter().map(|s| literal_chars(s)).sum()
    }

    /// True when the whole canonical `path` matches.
    pub fn matches(&self, path: &str) -> bool {
        let parts = split(path);
        let segs: Vec<&str> = self.segments.iter().map(String::as_str).collect();
        walk(&segs, &parts.iter().map(String::as_str).collect::<Vec<_>>())
    }
}

fn split(text: &str) -> Vec<String> {
    text.split('/').filter(|s| !s.is_empty()).map(str::to_string).collect()
}

fn walk(pat: &[&str], path: &[&str]) -> bool {
    match pat.split_first() {
        None => path.is_empty(),
        Some((&"**", rest)) => (0..=path.len()).any(|skip| walk(rest, &path[skip..])),
        Some((seg, rest)) => match path.split_first() {
            Some((name, tail)) => glob_match(seg, name) && walk(rest, tail),
            None => false,
        },
    }
}
