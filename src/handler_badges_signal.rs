//! Tab badges and notifications from what a terminal's program told us (OSC, bell).

use txv_core::cell::Style;
use txv_core::message::Message;
use txv_core::prelude::EventSink;
use txv_widgets::pty_signals::SignalBadge;
use txv_widgets::pty_terminal::PtyTerminal;
use txv_widgets::tab_panel::TabPanel;

use crate::app_palette::app_palette;
use crate::glyphs::glyphs;
use crate::slots::tab_key;

fn pty_at(panel: &mut TabPanel, i: usize) -> Option<&mut PtyTerminal> {
    let view = panel.view_at_mut(i)?;
    let any = view.as_any_mut()?;
    any.downcast_mut::<PtyTerminal>()
}

/// Badge glyph, its style and the state in one word for tab `i` when its
/// program sent signals; `None` leaves the decision to the tty-activity
/// fallback.
pub(crate) fn signal_badge(panel: &mut TabPanel, i: usize, spinner: char) -> Option<(String, Style, &'static str)> {
    let pty = pty_at(panel, i)?;
    let badge = pty.signal_badge()?;
    let (text, style) = badge_look(badge, spinner, pty.unread_signals());
    Some((text, style, state_word(badge)))
}

/// The state in one word, for Kiro tabs.
pub(crate) fn state_word(badge: SignalBadge) -> &'static str {
    match badge {
        SignalBadge::Error => "error",
        SignalBadge::NeedsInput => "waiting",
        SignalBadge::Working(_) => "working",
        SignalBadge::Unread => "done",
        SignalBadge::Idle => "idle",
    }
}

fn badge_look(badge: SignalBadge, spinner: char, unread: usize) -> (String, Style) {
    let g = glyphs();
    let p = app_palette();
    let look = p.badge();
    match badge {
        SignalBadge::Error => (g.signal_error.to_string(), look.error()),
        SignalBadge::NeedsInput => (g.signal_input.to_string(), look.attention()),
        SignalBadge::Working(None) => (spinner.to_string(), look.busy()),
        SignalBadge::Working(Some(n)) => (format!("{spinner}{n}%"), look.busy()),
        SignalBadge::Unread if unread > 0 => (format!("{}{unread}", g.signal_unread), look.unread()),
        SignalBadge::Unread => (g.signal_unread.to_string(), look.unread()),
        SignalBadge::Idle => ("○".to_string(), look.idle()),
    }
}

/// Send the notifications tab `i`'s program posted to the message ring.
pub(crate) fn forward_notifications(panel: &mut TabPanel, i: usize, sink: &EventSink) {
    let tab = panel.tab_label(i).map(tab_key).unwrap_or_default();
    let Some(pty) = pty_at(panel, i) else {
        return;
    };
    pty.drain_notifications(&mut |title, body| {
        let text = match title {
            Some(t) => format!("{tab}: {t}: {body}"),
            None => format!("{tab}: {body}"),
        };
        sink.push_command(
            txv_widgets::CM_STATUS_MESSAGE,
            Some(Box::new(Message::info("term", text))),
        );
    });
}
