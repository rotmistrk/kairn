//! The startup note on what the scan limits change for a root, compared
//! with the general settings: "~: Library, Movies ignored; repos searched
//! 2 levels deep; polling off. `:scan show`".

use super::effective::Effective;

/// How many extra ignore entries the note names before "and N more".
const NAMED: usize = 4;

/// The note for `root` (as shown to the user), or `None` when nothing
/// differs from `general` or `warn` is off.
pub fn limits_note(root: &str, eff: &Effective, general: &Effective) -> Option<String> {
    if !eff.warn() {
        return None;
    }
    let mut parts = Vec::new();
    if let Some(ignored) = extra_ignored(eff, general) {
        parts.push(ignored);
    }
    if eff.repos_depth() < general.repos_depth() {
        parts.push(match eff.repos_depth() {
            0 => "no repos searched below the root".to_string(),
            n => format!("repos searched {n} level{} deep", plural(n)),
        });
    }
    if eff.poll().is_none() && general.poll().is_some() {
        parts.push("polling off".to_string());
    }
    if let Some(d) = eff.tree_depth() {
        parts.push(format!("the tree loads {d} level{} on its own", plural(d)));
    }
    (!parts.is_empty()).then(|| format!("{root}: {}. `:scan show`", parts.join("; ")))
}

fn extra_ignored(eff: &Effective, general: &Effective) -> Option<String> {
    let extra: Vec<&str> = eff
        .ignore()
        .iter()
        .filter(|e| !general.ignore().contains(e))
        .map(String::as_str)
        .collect();
    if extra.is_empty() {
        return None;
    }
    let named = extra.iter().take(NAMED).copied().collect::<Vec<_>>().join(", ");
    Some(match extra.len().saturating_sub(NAMED) {
        0 => format!("{named} ignored"),
        more => format!("{named} and {more} more ignored"),
    })
}

fn plural(n: u32) -> &'static str {
    if n == 1 {
        ""
    } else {
        "s"
    }
}
