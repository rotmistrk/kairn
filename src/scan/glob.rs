//! Glob matching for one path segment: `*` any run of characters, `?` one.

/// True when `text` matches `pattern` as a whole.
pub fn glob_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    walk(&p, &t)
}

fn walk(p: &[char], t: &[char]) -> bool {
    match p.split_first() {
        None => t.is_empty(),
        Some(('*', rest)) => (0..=t.len()).any(|skip| walk(rest, &t[skip..])),
        Some((c, rest)) => match t.split_first() {
            Some((x, tail)) => (*c == '?' || c == x) && walk(rest, tail),
            None => false,
        },
    }
}

/// Number of characters in `pattern` that are not wildcards.
pub fn literal_chars(pattern: &str) -> usize {
    pattern.chars().filter(|c| *c != '*' && *c != '?').count()
}
