//! Kiro tab names: letters, digits, `.`, `_`, `-`, so they never need quoting
//! (M-x arguments, Tcl, JSON, the hook's shell command, tab titles).

/// Longest name kept, in characters.
pub const MAX_NAME_CHARS: usize = 40;

/// A usable tab name, and whether it had to be changed from what was typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KiroName {
    name: String,
    changed: bool,
}

impl KiroName {
    pub fn as_str(&self) -> &str {
        &self.name
    }
    pub fn into_name(self) -> String {
        self.name
    }
    /// True when the typed name was cleaned up.
    pub fn changed(&self) -> bool {
        self.changed
    }
}

fn allowed(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-'
}

/// Make `raw` a tab name: every run of other characters becomes one `-`,
/// dashes at the ends go, at most `MAX_NAME_CHARS` are kept.
///
/// # Errors
/// A message when nothing usable is left.
pub fn sanitize_name(raw: &str) -> Result<KiroName, String> {
    let mut name = String::new();
    for c in raw.trim().chars() {
        if allowed(c) {
            name.push(c);
        } else if !name.ends_with('-') {
            name.push('-');
        }
    }
    let trimmed: String = name.trim_matches('-').chars().take(MAX_NAME_CHARS).collect();
    let name = trimmed.trim_end_matches('-').to_string();
    if name.is_empty() {
        return Err(format!("{raw:?} is not a usable tab name"));
    }
    let changed = name != raw;
    Ok(KiroName { name, changed })
}

#[cfg(test)]
#[path = "kiro_name_tests.rs"]
mod tests;
