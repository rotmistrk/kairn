// Marker for mcp-lint: #[cfg(test)]
//! What kairn writes to iTerm2, byte for byte.

use std::sync::{Arc, Mutex};

use super::*;
use SignalBadge::*;

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if let Ok(mut v) = self.0.lock() {
            v.extend_from_slice(buf);
        }
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Captured {
    fn take(&self) -> String {
        self.0
            .lock()
            .map(|mut v| String::from_utf8_lossy(&std::mem::take(&mut *v)).into_owned())
            .unwrap_or_default()
    }
}

fn started(tmux: bool) -> (ItermOut, Captured) {
    let cap = Captured::default();
    (ItermOut::start(Some(Box::new(cap.clone())), tmux), cap)
}

fn tabs(list: &[(&str, SignalBadge)]) -> Vec<(String, SignalBadge)> {
    list.iter().map(|(t, b)| (t.to_string(), *b)).collect()
}

#[test]
fn the_bar_and_status_are_sent_on_change_only() {
    let (mut it, cap) = started(false);
    let now = Instant::now();
    it.update(&tabs(&[("Kiro:a", Working(None))]), now);
    assert_eq!(
        cap.take(),
        "\x1b]9;4;3\x07\x1b]1337;SetUserVar=kairn_status=MSB3b3JraW5n\x07"
    );
    it.update(&tabs(&[("Kiro:a", Working(None))]), now + Duration::from_secs(1));
    assert_eq!(cap.take(), "", "nothing new");
}

#[test]
fn an_active_bar_is_resent_before_iterm_hides_it() {
    let (mut it, cap) = started(false);
    let now = Instant::now();
    it.update(&tabs(&[("Kiro:a", NeedsInput)]), now);
    cap.take();
    it.update(&tabs(&[("Kiro:a", NeedsInput)]), now + RESEND);
    assert_eq!(cap.take(), "\x1b]9;4;4\x07");
}

#[test]
fn a_cleared_bar_is_not_resent() {
    let (mut it, cap) = started(false);
    let now = Instant::now();
    it.update(&tabs(&[("Kiro:a", Idle)]), now);
    cap.take();
    it.update(&tabs(&[("Kiro:a", Idle)]), now + RESEND * 3);
    assert_eq!(cap.take(), "");
}

#[test]
fn notifications_only_while_kairn_is_not_focused() {
    let (mut it, cap) = started(false);
    let now = Instant::now();
    it.update(&tabs(&[("Kiro:a", Working(None))]), now);
    it.set_focused(true);
    it.update(&tabs(&[("Kiro:a", NeedsInput)]), now);
    assert!(!cap.take().contains("\x1b]9;kairn"), "focused: no notification");
    it.update(&tabs(&[("Kiro:a", Working(None))]), now);
    it.set_focused(false);
    it.update(&tabs(&[("Kiro:a", Unread)]), now);
    assert!(cap.take().contains("\x1b]9;kairn: Kiro:a finished\x07"));
}

#[test]
fn unknown_focus_means_no_notifications() {
    let (mut it, cap) = started(false);
    let now = Instant::now();
    it.update(&tabs(&[("Kiro:a", Working(None))]), now);
    it.update(&tabs(&[("Kiro:a", NeedsInput)]), now);
    assert!(!cap.take().contains("\x1b]9;kairn"));
}

#[test]
fn inside_tmux_everything_is_wrapped() {
    let (mut it, cap) = started(true);
    it.update(&tabs(&[("Kiro:a", Working(None))]), Instant::now());
    let out = cap.take();
    assert!(out.starts_with("\x1bPtmux;\x1b\x1b]9;4;3\x07\x1b\\"), "{out:?}");
}

#[test]
fn exit_clears_bar_and_status_and_off_writes_nothing() {
    let (mut it, cap) = started(false);
    it.clear();
    assert_eq!(cap.take(), "\x1b]9;4;0\x07\x1b]1337;SetUserVar=kairn_status=\x07");
    let mut off = ItermOut::start(None, false);
    off.update(&tabs(&[("Kiro:a", Working(None))]), Instant::now());
    off.clear();
    assert!(!off.is_on());
}
