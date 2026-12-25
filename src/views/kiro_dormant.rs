//! A restored Kiro tab before Kiro runs: it starts when the tab is first used.

use txv_core::cell::Style;
use txv_core::prelude::*;

use txv_widgets::TabLabel;

use crate::commands::CM_KIRO_WAKE;
use crate::slots::tab_key;

/// Placeholder for a restored Kiro tab; asks for the real terminal (once) when
/// it gets focus or a key.
pub struct KiroDormantView {
    state: ViewState,
    label: TabLabel,
    title: String,
    lines: Vec<String>,
    requested: bool,
}

impl KiroDormantView {
    /// The placeholder of agent tab `label` (its kind names the product).
    pub fn new(label: &TabLabel, session_id: Option<&str>, agent: Option<&str>) -> Self {
        let title = tab_key(label);
        let session = match session_id {
            Some(id) => format!("resumes session {id}"),
            None => "starts a new conversation".to_string(),
        };
        let product = label.kind();
        let which = match (agent, product) {
            (Some(a), _) => format!(" (agent {a})"),
            (None, "Kiro") => " (agent kairn)".to_string(),
            (None, _) => String::new(),
        };
        let lines = vec![
            title.clone(),
            format!("{session}{which}"),
            String::new(),
            format!("{product} starts when you use this tab."),
        ];
        Self {
            state: ViewState::default(),
            label: label.clone(),
            title,
            lines,
            requested: false,
        }
    }

    /// Show why the tab is waiting (e.g. a retry) and ask again on next use.
    pub fn with_note(mut self, note: &str) -> Self {
        self.lines.push(String::new());
        self.lines.push(note.to_string());
        self
    }

    /// Ask kairn for the real terminal; once.
    fn wake(&mut self) {
        if self.requested {
            return;
        }
        self.requested = true;
        self.state.put_command(CM_KIRO_WAKE, Some(Box::new(self.label.clone())));
    }
}

impl View for KiroDormantView {
    delegate_view_state!(state, override { title, draw, select });

    fn title(&self) -> &str {
        &self.title
    }

    fn select(&mut self) {
        self.state.set_focused(true);
        self.state.mark_dirty();
        self.wake();
    }

    fn draw(&mut self) {
        let w = self.state.buffer_mut().width();
        let h = self.state.buffer_mut().height();
        if w == 0 || h == 0 {
            return;
        }
        let dim = palette().style(StyleId::Dim);
        let top = h.saturating_sub(self.lines.len() as u16) / 2;
        for row in 0..h {
            let text = row
                .checked_sub(top)
                .and_then(|i| self.lines.get(i as usize))
                .map_or("", String::as_str);
            let style = if text.is_empty() {
                Style::default()
            } else {
                dim
            };
            self.state
                .buffer_mut()
                .print_line(0, row, &format!("  {text}"), w, style);
        }
    }

    fn handle(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Key(_) | Event::Paste(_) => {
                self.wake();
                HandleResult::Consumed
            }
            _ => HandleResult::Ignored,
        }
    }
}
