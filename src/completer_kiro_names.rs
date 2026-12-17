//! `M-x kiro --name=` completion: closed Kiro tabs that can be reopened.

use txv_core::complete::CompletionVisitor;
use txv_widgets::fuzzy_match_positions;

use crate::completer_entry::Entry;
use crate::kiro_registry::NamedTabs;
use crate::kiro_session::now_secs;

/// Closed tabs whose name fuzzy-matches `partial`, newest first. Open tabs
/// are left out: the tab dropdown lists those. `command` is `kiro` or `claude`.
pub(crate) fn complete_kiro_names(
    partial: &str,
    names: &NamedTabs,
    command: &str,
    visitor: &mut CompletionVisitor<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    let needle = partial.to_lowercase();
    let Ok(list) = names.lock() else {
        log::error!("kiro closed names: lock poisoned");
        return Ok(());
    };
    let now = now_secs();
    for closed in list.iter().filter(|t| !t.is_open()) {
        if !fuzzy_matches(closed.name(), &needle) {
            continue;
        }
        let when = age(now.saturating_sub(closed.last_used()));
        let detail = match command {
            "kiro" => format!("{}, {when}", closed.agent().unwrap_or("kairn")),
            _ => when,
        };
        let e = Entry {
            text: format!("{command} --name={}", closed.name()),
            display: format!("{}  ({detail})", closed.name()),
            kind: "session",
        };
        if !visitor(&e)? {
            break;
        }
    }
    Ok(())
}

/// `needle` (lowercase) is a subsequence of `haystack`; an empty needle matches everything.
pub(crate) fn fuzzy_matches(haystack: &str, needle: &str) -> bool {
    needle.is_empty() || fuzzy_match_positions(&haystack.to_lowercase(), needle).is_some()
}

/// How long ago, roughly: `5m ago`, `3h ago`, `2d ago`.
pub(crate) fn age(secs: u64) -> String {
    match secs {
        s if s < 60 => "just now".to_string(),
        s if s < 3600 => format!("{}m ago", s / 60),
        s if s < 86_400 => format!("{}h ago", s / 3600),
        s => format!("{}d ago", s / 86_400),
    }
}

#[cfg(test)]
mod tests {
    use super::{age, fuzzy_matches};

    #[test]
    fn an_empty_pattern_matches_everything_and_case_is_ignored() {
        assert!(fuzzy_matches("Review", ""));
        assert!(fuzzy_matches("Review-API", "rvap"));
        assert!(!fuzzy_matches("notes", "rv"));
    }

    #[test]
    fn age_rounds_down_to_the_largest_unit() {
        assert_eq!(age(5), "just now");
        assert_eq!(age(125), "2m ago");
        assert_eq!(age(3 * 3600 + 59), "3h ago");
        assert_eq!(age(2 * 86_400 + 5), "2d ago");
    }
}
