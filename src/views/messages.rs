//! MessagesView — displays application message log from shared ring buffer.

use std::sync::{Arc, Mutex};

use txv_core::keymap::KeyBound;
use txv_core::prelude::*;

use crate::app_palette::app_palette;
use crate::keymap::{ClassKeys, KeyDispatch, SharedBindings};
use crate::local_time::LocalTime;
use crate::message_ring::MessageRing;
use crate::views::list_window::ListWindow;

#[path = "messages_keys.rs"]
mod messages_keys;

pub struct MessagesView {
    state: ViewState,
    ring: Arc<Mutex<MessageRing>>,
    scroll: usize,
    last_gen: u64,
    /// The live `messages` key bindings.
    keys: ClassKeys,
}

impl MessagesView {
    /// `bindings`: the application's key bindings (class `messages`).
    pub fn new(ring: Arc<Mutex<MessageRing>>, bindings: SharedBindings) -> Self {
        Self {
            state: ViewState::default(),
            ring,
            scroll: 0,
            last_gen: 0,
            keys: ClassKeys::new(Self::binding_class(), bindings),
        }
    }

    fn collect_visible_lines(&self, rows: usize) -> Vec<(String, Style)> {
        let ring = match self.ring.lock() {
            Ok(r) => r,
            Err(_) => return Vec::new(),
        };
        let entries = ring.entries();
        let total = entries.len();
        let start = total.saturating_sub(rows + self.scroll);
        (0..rows)
            .map(|row| {
                entries
                    .get(start + row)
                    .map(format_msg_line)
                    .unwrap_or_else(|| (String::new(), Style::default()))
            })
            .collect()
    }

    /// PgUp/PgDn. `scroll` counts rows up from the newest message, so convert
    /// to a top offset, page, and convert back.
    fn page(&mut self, code: KeyCode) {
        let total = self.ring.lock().map(|r| r.len()).unwrap_or(0);
        let rows = self.state.bounds().h() as usize;
        let bottom_top = total.saturating_sub(rows);
        let top = bottom_top.saturating_sub(self.scroll);
        if let Some(w) = ListWindow::at(top, top).rows(rows, total).paged(code) {
            self.scroll = bottom_top.saturating_sub(w.scroll());
            self.state.mark_dirty();
        }
    }
}

fn format_msg_line(msg: &txv_core::message::Message) -> (String, Style) {
    let t = msg.timestamp() as i64;
    let (hrs, mins, secs) = LocalTime::at(t).hms();
    let suffix = if msg.count() > 1 {
        format!(" (×{})", msg.count())
    } else {
        String::new()
    };
    let line = format!(
        "[{hrs:02}:{mins:02}:{secs:02}] [{:>4}] [{}] {}{}",
        msg.level().label(),
        msg.origin(),
        msg.text(),
        suffix,
    );
    let app = app_palette();
    let style = match msg.level() {
        MsgLevel::Error => app.msg().error(),
        MsgLevel::Warn => app.msg().warning(),
        MsgLevel::Debug => app.msg().debug(),
        MsgLevel::Info => app.msg().info(),
    };
    (line, style)
}

impl View for MessagesView {
    delegate_view_state!(state, override { title, select, unselect });

    fn select(&mut self) {
        self.state.set_focused(true);
        self.state.mark_dirty();
        self.keys.focused();
    }

    fn unselect(&mut self) {
        self.state.set_focused(false);
        self.state.mark_dirty();
        self.keys.unfocused();
    }

    fn title(&self) -> &str {
        "Messages"
    }

    fn draw(&mut self) {
        let w = self.state.buffer_mut().width();
        let h = self.state.buffer_mut().height();
        if w == 0 || h == 0 {
            return;
        }
        let lines = self.collect_visible_lines(h as usize);
        for (row, (line, style)) in lines.iter().enumerate() {
            self.state.buffer_mut().print_line(0, row as u16, line, w, *style);
        }
    }

    fn handle(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Key(key) => {
                let result = self.dispatch_key(*key);
                self.state.mark_dirty();
                result
            }
            Event::Tick => {
                self.refresh_on_new_messages();
                HandleResult::Ignored
            }
            _ => HandleResult::Ignored,
        }
    }
}

impl MessagesView {
    /// Messages in the ring.
    fn total(&self) -> usize {
        self.ring.lock().map(|r| r.len()).unwrap_or(0)
    }

    fn refresh_on_new_messages(&mut self) {
        let gen = self.ring.lock().map(|r| r.generation()).unwrap_or(0);
        if gen != self.last_gen {
            self.last_gen = gen;
            self.state.mark_dirty();
        }
    }
}
