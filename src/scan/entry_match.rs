//! Matching a path below the root against ignore/hide entries.

use super::glob::glob_match;

/// True when `rel` matches any entry. An entry without `/` matches any
/// single component of `rel`; one with `/` matches that many components
/// anywhere in `rel`.
pub fn any_matches(entries: &[String], rel: &str) -> bool {
    let parts: Vec<&str> = rel.split('/').filter(|s| !s.is_empty()).collect();
    entries.iter().any(|e| entry_matches(e, &parts))
}

fn entry_matches(entry: &str, parts: &[&str]) -> bool {
    let want: Vec<&str> = entry.split('/').filter(|s| !s.is_empty()).collect();
    if want.is_empty() || want.len() > parts.len() {
        return false;
    }
    parts
        .windows(want.len())
        .any(|w| w.iter().zip(&want).all(|(p, g)| glob_match(g, p)))
}
