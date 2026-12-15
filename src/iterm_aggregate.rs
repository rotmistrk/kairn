//! One state for all Kiro tabs: the iTerm2 progress bar and the status text.

use txv_widgets::pty_signals::SignalBadge;

use crate::iterm_seq::Progress;

/// The progress bar for these tab states: waiting wins, then error, then working.
pub fn aggregate(badges: &[SignalBadge]) -> Progress {
    let any = |f: fn(&SignalBadge) -> bool| badges.iter().any(f);
    if any(|b| *b == SignalBadge::NeedsInput) {
        Progress::Waiting
    } else if any(|b| *b == SignalBadge::Error) {
        Progress::Error
    } else if any(|b| matches!(b, SignalBadge::Working(_))) {
        Progress::Working
    } else {
        Progress::Clear
    }
}

/// `2 working, 1 waiting` (zero counts left out; empty without tabs).
pub fn status_text(badges: &[SignalBadge]) -> String {
    let count = |f: fn(&SignalBadge) -> bool| badges.iter().filter(|b| f(b)).count();
    let parts = [
        (count(|b| *b == SignalBadge::NeedsInput), "waiting"),
        (count(|b| *b == SignalBadge::Error), "error"),
        (count(|b| matches!(b, SignalBadge::Working(_))), "working"),
        (count(|b| *b == SignalBadge::Unread), "done"),
    ];
    let shown: Vec<String> = parts
        .iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, word)| format!("{n} {word}"))
        .collect();
    shown.join(", ")
}

/// What to tell the user when a tab goes from `before` to `now`, if anything.
pub fn transition_note(title: &str, before: Option<SignalBadge>, now: SignalBadge) -> Option<String> {
    let was_working = matches!(before, Some(SignalBadge::Working(_)));
    match now {
        SignalBadge::NeedsInput if before != Some(SignalBadge::NeedsInput) => {
            Some(format!("{title} is waiting for you"))
        }
        SignalBadge::Unread | SignalBadge::Idle if was_working => Some(format!("{title} finished")),
        SignalBadge::Error if before != Some(SignalBadge::Error) => Some(format!("{title} reports an error")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use SignalBadge::*;

    #[test]
    fn waiting_beats_error_beats_working() {
        assert_eq!(aggregate(&[]), Progress::Clear);
        assert_eq!(aggregate(&[Idle, Unread]), Progress::Clear);
        assert_eq!(aggregate(&[Idle, Working(None)]), Progress::Working);
        assert_eq!(aggregate(&[Working(Some(3)), Error]), Progress::Error);
        assert_eq!(aggregate(&[Error, NeedsInput, Working(None)]), Progress::Waiting);
    }

    #[test]
    fn the_status_counts_what_matters() {
        assert_eq!(status_text(&[]), "");
        assert_eq!(
            status_text(&[Working(None), NeedsInput, Working(Some(1)), Idle]),
            "1 waiting, 2 working"
        );
        assert_eq!(status_text(&[Unread]), "1 done");
    }

    #[test]
    fn notes_for_finishing_waiting_and_errors_only() {
        assert_eq!(
            transition_note("K", Some(Working(None)), Unread).as_deref(),
            Some("K finished")
        );
        assert_eq!(
            transition_note("K", Some(Working(None)), NeedsInput).as_deref(),
            Some("K is waiting for you")
        );
        assert_eq!(
            transition_note("K", Some(NeedsInput), NeedsInput),
            None,
            "once per wait"
        );
        assert_eq!(transition_note("K", Some(Idle), Idle), None);
        assert_eq!(transition_note("K", None, Working(None)), None);
        assert_eq!(
            transition_note("K", Some(Working(None)), Error).as_deref(),
            Some("K reports an error")
        );
    }
}
