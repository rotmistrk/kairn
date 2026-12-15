//! `M-x kiro --resume-id=` completion: every Kiro session of the project.

use txv_core::complete::CompletionVisitor;

use crate::completer_entry::Entry;
use crate::completer_kiro_names::fuzzy_matches;
use crate::kiro_registry::NamedTabs;
use crate::kiro_session_info::KiroSessionInfo;
use crate::kiro_session_list::KiroSessionList;

/// At most this many sessions are offered (a project can have hundreds).
const MAX_SHOWN: usize = 30;

/// Longest title shown.
const TITLE_CHARS: usize = 50;

/// Sessions whose title or id fuzzy-matches `partial`, newest first, each with
/// the kairn tab that has it, if any.
pub(crate) fn complete_kiro_sessions(
    partial: &str,
    sessions: &KiroSessionList,
    tabs: &NamedTabs,
    visitor: &mut CompletionVisitor<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    let needle = partial.to_lowercase();
    let mut shown = Vec::new();
    sessions.visit(&mut |s| {
        if fuzzy_matches(&format!("{} {}", s.title(), s.id()), &needle) {
            shown.push(s.clone());
        }
        shown.len() < MAX_SHOWN
    });
    for s in &shown {
        let e = Entry {
            text: format!("kiro --resume-id={}", s.id()),
            display: describe(s, tab_of(tabs, s.id()).as_deref()),
            kind: "session",
        };
        if !visitor(&e)? {
            break;
        }
    }
    Ok(())
}

/// `title  sess_ab12…  2026-12-15 18:33  [Kiro:review]`
fn describe(s: &KiroSessionInfo, tab: Option<&str>) -> String {
    let mut title: String = s.title().chars().take(TITLE_CHARS).collect();
    if s.title().chars().count() > TITLE_CHARS {
        title.push('…');
    }
    if title.is_empty() {
        title = "(no title)".to_string();
    }
    let id: String = s.id().chars().take(13).collect();
    let when = s.updated().get(..16).unwrap_or(s.updated()).replace('T', " ");
    match tab {
        Some(t) => format!("{title}  {id}…  {when}  [{t}]"),
        None => format!("{title}  {id}…  {when}"),
    }
}

/// `Kiro:NAME` (open) or `NAME, closed` for the tab that has this session.
fn tab_of(tabs: &NamedTabs, session_id: &str) -> Option<String> {
    let list = tabs.lock().ok()?;
    let tab = list.iter().find(|t| t.session_id() == Some(session_id))?;
    Some(match tab.is_open() {
        true => format!("Kiro:{}", tab.name()),
        false => format!("{}, closed", tab.name()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_shows_title_short_id_time_and_tab() {
        let s = KiroSessionInfo::new("sess_0123456789abcdef", "Fix the build", "2026-12-15T18:33:56.835Z");
        assert_eq!(
            describe(&s, Some("Kiro:review")),
            "Fix the build  sess_01234567…  2026-12-15 18:33  [Kiro:review]"
        );
        let untitled = KiroSessionInfo::new("x", "", "");
        assert_eq!(describe(&untitled, None), "(no title)  x…  ");
    }

    #[test]
    fn a_long_title_is_cut() {
        let s = KiroSessionInfo::new("id", &"t".repeat(80), "2026-12-15T18:33:56Z");
        assert!(describe(&s, None).starts_with(&format!("{}…", "t".repeat(TITLE_CHARS))));
    }
}
