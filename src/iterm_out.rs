//! kairn's state for iTerm2: the progress bar, notifications while kairn is
//! not focused, and a status variable. Written to the terminal (`/dev/tty`),
//! wrapped for tmux when kairn runs inside it.

use std::collections::HashMap;
use std::io::Write;
use std::time::{Duration, Instant};

use txv_widgets::pty_signals::SignalBadge;

use crate::iterm_aggregate::{aggregate, status_text, transition_note};
use crate::iterm_seq::{notify, progress, set_user_var, tmux_wrap, Progress};

/// iTerm2 hides a progress bar after 15 s without an update; resend before that.
const RESEND: Duration = Duration::from_secs(10);

/// The status variable (`\(user.kairn_status)` in iTerm2).
pub const STATUS_VAR: &str = "kairn_status";

/// What kairn last told iTerm2, and where to write.
#[derive(Default)]
pub struct ItermOut {
    out: Option<Box<dyn Write + Send>>,
    tmux: bool,
    progress: Option<Progress>,
    sent_at: Option<Instant>,
    status: String,
    /// Focus of the terminal kairn runs in; `None` until it reported one.
    focused: Option<bool>,
    last: HashMap<String, SignalBadge>,
}

impl ItermOut {
    /// Report to `out`; `tmux`: wrap for tmux passthrough. `None`: report nothing.
    pub fn start(out: Option<Box<dyn Write + Send>>, tmux: bool) -> Self {
        Self {
            out,
            tmux,
            ..Self::default()
        }
    }

    pub fn is_on(&self) -> bool {
        self.out.is_some()
    }

    pub fn set_focused(&mut self, focused: bool) {
        self.focused = Some(focused);
    }

    /// The Kiro tabs and their states now: update the bar, the status and,
    /// while kairn is not focused, notify about finished and waiting tabs.
    pub fn update(&mut self, tabs: &[(String, SignalBadge)], now: Instant) {
        if !self.is_on() {
            return;
        }
        let badges: Vec<SignalBadge> = tabs.iter().map(|(_, b)| *b).collect();
        self.send_progress(aggregate(&badges), now);
        let status = status_text(&badges);
        if status != self.status {
            self.write(&set_user_var(STATUS_VAR, &status));
            self.status = status;
        }
        self.notify_changes(tabs);
    }

    fn send_progress(&mut self, p: Progress, now: Instant) {
        let stale = self.sent_at.is_some_and(|t| now.duration_since(t) >= RESEND);
        let changed = self.progress != Some(p);
        if changed || (p != Progress::Clear && stale) {
            self.write(&progress(p));
            self.progress = Some(p);
            self.sent_at = Some(now);
        }
    }

    fn notify_changes(&mut self, tabs: &[(String, SignalBadge)]) {
        let away = self.focused == Some(false);
        let mut last = HashMap::new();
        for (title, badge) in tabs {
            let note = transition_note(title, self.last.get(title).copied(), *badge);
            if let Some(text) = note.filter(|_| away) {
                self.write(&notify(&format!("kairn: {text}")));
            }
            last.insert(title.clone(), *badge);
        }
        self.last = last;
    }

    /// kairn exits: take the bar and the status away.
    pub fn clear(&mut self) {
        if self.is_on() {
            self.write(&progress(Progress::Clear));
            self.write(&set_user_var(STATUS_VAR, ""));
        }
    }

    fn write(&mut self, seq: &str) {
        let seq = if self.tmux {
            tmux_wrap(seq)
        } else {
            seq.to_string()
        };
        let Some(out) = self.out.as_mut() else {
            return;
        };
        if let Err(e) = out.write_all(seq.as_bytes()).and_then(|()| out.flush()) {
            log::warn!("iterm2 output: {e}; stopping it");
            self.out = None;
        }
    }
}

#[cfg(test)]
#[path = "iterm_out_tests.rs"]
mod tests;
