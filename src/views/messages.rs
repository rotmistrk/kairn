//! MessagesView — displays application message log from shared ring buffer.

use std::mem;
use std::sync::{Arc, Mutex};

use txv_core::prelude::*;

use crate::app_palette::app_palette;
use crate::message_ring::MessageRing;
use crate::views::list_window::ListWindow;

pub struct MessagesView {
    state: ViewState,
    ring: Arc<Mutex<MessageRing>>,
    scroll: usize,
    last_gen: u64,
}

impl MessagesView {
    pub fn new(ring: Arc<Mutex<MessageRing>>) -> Self {
        Self {
            state: ViewState::default(),
            ring,
            scroll: 0,
            last_gen: 0,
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
    let (hrs, mins, secs) = epoch_to_local_hms(t);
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
    delegate_view_state!(state, override { title });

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
            Event::Key(key) => self.handle_key(key.code()),
            Event::Tick => {
                self.refresh_on_new_messages();
                HandleResult::Ignored
            }
            _ => HandleResult::Ignored,
        }
    }
}

impl MessagesView {
    /// Scroll keys. `scroll` counts rows up from the newest message.
    fn handle_key(&mut self, code: KeyCode) -> HandleResult {
        let total = self.ring.lock().map(|r| r.len()).unwrap_or(0);
        match code {
            KeyCode::Up | KeyCode::Char('k') => {
                if self.scroll < total {
                    self.scroll += 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::Home | KeyCode::Char('g') => self.scroll = total.saturating_sub(1),
            KeyCode::End | KeyCode::Char('G') => self.scroll = 0,
            KeyCode::PageUp | KeyCode::PageDown => self.page(code),
            _ => return HandleResult::Ignored,
        }
        self.state.mark_dirty();
        HandleResult::Consumed
    }

    fn refresh_on_new_messages(&mut self) {
        let gen = self.ring.lock().map(|r| r.generation()).unwrap_or(0);
        if gen != self.last_gen {
            self.last_gen = gen;
            self.state.mark_dirty();
        }
    }
}

fn epoch_to_local_hms(epoch: i64) -> (u64, u64, u64) {
    #[cfg(unix)]
    {
        let mut tm: libc::tm = unsafe { mem::zeroed() };
        unsafe { libc::localtime_r(&epoch, &mut tm) };
        (tm.tm_hour as u64, tm.tm_min as u64, tm.tm_sec as u64)
    }
    #[cfg(not(unix))]
    {
        let hrs = ((epoch / 3600) % 24) as u64;
        let mins = ((epoch / 60) % 60) as u64;
        let secs = (epoch % 60) as u64;
        (hrs, mins, secs)
    }
}
