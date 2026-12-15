//! Tab badges and notifications from what a terminal's program told us (OSC, bell).

use txv_core::cell::Style;
use txv_core::message::Message;
use txv_core::prelude::EventSink;
use txv_widgets::pty_signals::SignalBadge;
use txv_widgets::pty_terminal::PtyTerminal;
use txv_widgets::tab_panel::TabPanel;

use crate::app_palette::app_palette;
use crate::glyphs::glyphs;

fn pty_at(panel: &mut TabPanel, i: usize) -> Option<&mut PtyTerminal> {
    let view = panel.view_at_mut(i)?;
    let any = view.as_any_mut()?;
    any.downcast_mut::<PtyTerminal>()
}

/// Badge text and style for tab `i` when its program sent signals; `None`
/// leaves the decision to the tty-activity fallback. With `words` the state
/// is also written out (`◐ working`): the third part of a Kiro tab's title.
pub(crate) fn signal_badge(panel: &mut TabPanel, i: usize, spinner: char, words: bool) -> Option<(String, Style)> {
    let pty = pty_at(panel, i)?;
    let badge = pty.signal_badge()?;
    let (text, style) = badge_look(badge, spinner, pty.unread_signals());
    if !words {
        return Some((text, style));
    }
    Some((format!("{text} {}", state_word(badge)), style))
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
        SignalBadge::Error => (format!(" {}", g.signal_error), look.error()),
        SignalBadge::NeedsInput => (format!(" {}", g.signal_input), look.attention()),
        SignalBadge::Working(None) => (format!(" {spinner}"), look.busy()),
        SignalBadge::Working(Some(n)) => (format!(" {spinner}{n}%"), look.busy()),
        SignalBadge::Unread if unread > 0 => (format!(" {}{unread}", g.signal_unread), look.unread()),
        SignalBadge::Unread => (format!(" {}", g.signal_unread), look.unread()),
        SignalBadge::Idle => (" ○".to_string(), look.idle()),
    }
}

/// Send the notifications tab `i`'s program posted to the message ring.
pub(crate) fn forward_notifications(panel: &mut TabPanel, i: usize, sink: &EventSink) {
    let tab = panel.tab_title(i).unwrap_or_default().to_string();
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
