//! WelcomeView — shown when center slot has no tabs.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;

use txv_core::cell::Style;
use txv_core::image::{ImageData, ImageTransform};
use txv_core::keymap::KeyBound;
use txv_core::prelude::*;

use crate::cairn_logo::generate_cairn_logo;
use crate::glyphs::glyphs;
use crate::keymap::{ClassKeys, KeyDispatch, SharedBindings};
use crate::tool_check::{self, ToolStatus};

#[path = "welcome_keys.rs"]
mod welcome_keys;

pub struct WelcomeView {
    state: ViewState,
    tools: Option<Vec<ToolStatus>>,
    /// Tool check running in the background; None once its result is in.
    pending_tools: Option<Receiver<Vec<ToolStatus>>>,
    /// The live `welcome` key bindings.
    keys: ClassKeys,
}

impl WelcomeView {
    /// Starts checking the installed tools (LSP servers, kiro-cli) right away;
    /// every Welcome tab checks afresh, so newly installed tools show up.
    /// `bindings`: the application's key bindings (class `welcome`).
    pub fn new(root_dir: PathBuf, bindings: SharedBindings) -> Self {
        Self {
            state: ViewState::default(),
            tools: None,
            pending_tools: tool_check::check_all_tools_async(&root_dir),
            keys: ClassKeys::new(Self::binding_class(), bindings),
        }
    }

    /// Show the tool check result once it has arrived.
    fn take_tools(&mut self) {
        let Some(rx) = &self.pending_tools else {
            return;
        };
        match rx.try_recv() {
            Ok(tools) => {
                self.tools = Some(tools);
                self.pending_tools = None;
                self.state.mark_dirty();
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                log::warn!("tool check ended without a result");
                self.pending_tools = None;
            }
        }
    }

    fn place_logo(&mut self, view_w: u16, text_start: u16) {
        let (iw, ih, pixels) = generate_cairn_logo();
        let img = Arc::new(ImageData::new(iw, ih, pixels));
        let img_cells_h: u16 = 4;
        let img_cells_w: u16 = 8;
        let y = text_start.saturating_sub(img_cells_h + 1);
        let x = view_w.saturating_sub(img_cells_w) / 2;
        let rect = Rect::new(x, y, img_cells_w, img_cells_h);
        self.state.buffer_mut().place_image(rect, img, ImageTransform::Fit);
    }
    fn build_lines(&self, dim: Style, bright: Style) -> Vec<(String, Style)> {
        let mut lines: Vec<(String, Style)> = vec![
            ("╦╔═╔═╗╦╦═╗╔╗╔".into(), bright),
            ("╠╩╗╠═╣║╠╦╝║║║".into(), bright),
            ("╩ ╩╩ ╩╩╩╚═╝╚╝".into(), bright),
            (String::new(), dim),
            ("Navigate files in tree (F2), Enter to open".into(), dim),
            (":e <file>  to open by name".into(), dim),
            (":q  close tab   :w  save".into(), dim),
            (String::new(), dim),
            ("F1:Help  F5:Zoom  M-x:Command  Ctrl-Q:Quit".into(), dim),
            (":help tutorial  for quick start guide".into(), dim),
        ];

        if let Some(tools) = &self.tools {
            lines.push((String::new(), dim));
            let pal = palette();
            let g = glyphs();
            let green = pal.style(StyleId::StateSuccess);
            let gray = pal.style(StyleId::Dim);
            for tool in tools {
                if tool.found {
                    let ver = tool.version.as_deref().unwrap_or("");
                    lines.push((format!("  {} {} {}", g.check, tool.name, ver), green));
                } else {
                    lines.push((format!("  {} {} — {}", g.cross, tool.name, tool.install_hint), gray));
                }
            }
        }
        lines
    }
}

impl View for WelcomeView {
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
        "Welcome"
    }

    fn draw(&mut self) {
        let w = self.state.buffer_mut().width();
        let h = self.state.buffer_mut().height();
        if w == 0 || h == 0 {
            return;
        }
        let pal = palette();
        let dim = pal.style(StyleId::Dim);
        let bright = pal.style(StyleId::Bright);

        let lines = self.build_lines(dim, bright);

        let start_y = h.saturating_sub(lines.len() as u16) / 2;
        for row in 0..h {
            let line_i = (row as i32) - (start_y as i32);
            if line_i >= 0 && (line_i as usize) < lines.len() {
                let (ref text, style) = lines[line_i as usize];
                let pad_left = w.saturating_sub(display_width(text, 1)) / 2;
                let left_spaces: String = " ".repeat(pad_left as usize);
                let centered = format!("{}{}", left_spaces, text);
                self.state.buffer_mut().print_line(0, row, &centered, w, style);
            } else {
                self.state.buffer_mut().print_line(0, row, "", w, Style::default());
            }
        }
        // Logo disabled: terminal rendering issues (hang + bleed-through)
        // TODO: re-enable after fixing txv image layer
        // self.place_logo(w, start_y);
    }

    fn handle(&mut self, event: &Event) -> HandleResult {
        if let Event::Tick = event {
            self.take_tools();
            return HandleResult::Ignored;
        }
        if let Event::Key(key) = event {
            return self.dispatch_key(*key);
        }
        HandleResult::Ignored
    }
}
