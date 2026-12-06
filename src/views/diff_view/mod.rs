//! DiffView — standalone diff viewer that replaces editor tab during diff mode.
//!
//! Uses GroupState to host an InputLine for command mode (: prefix),
//! same pattern as txv-edit's EditorView.

mod completer;
mod draw;
mod draw_sbs;
mod handle;
mod key_actions;
mod sbs_cell;

use crate::keymap::{ClassKeys, KeyDispatch, SharedBindings};
use std::path::PathBuf;
use txv_core::keymap::KeyBound;

use txv_core::palette::{palette, StyleId};
use txv_core::prelude::*;

use crate::views::editor::diff_model::DiffState;
use completer::DiffCompleter;

/// Standalone diff view replacing the editor tab.
pub struct DiffView {
    group: GroupState,
    ds: DiffState,
    buf_lines: Vec<String>,
    path: PathBuf,
    show_numbers: bool,
    display_title: String,
    cmd_active: bool,
    cmdline_prefix: char,
    sbs_mode: bool,
    base_text: String,
    /// The live `diff` key bindings.
    keys: ClassKeys,
}

impl DiffView {
    /// `bindings`: the application's key bindings (class `diff`).
    pub fn new(ds: DiffState, buf_content: &str, path: PathBuf, show_numbers: bool, bindings: SharedBindings) -> Self {
        use txv_widgets::input_line::InputLine;

        let buf_lines: Vec<String> = buf_content.lines().map(|l| l.to_string()).collect();
        let name = path
            .file_name()
            .map(|f| f.to_string_lossy().to_string())
            .unwrap_or_default();
        let display_title = format!("[{}] {name}", ds.base_ref);
        let mut group = GroupState::new(ViewOptions::default());
        let il = InputLine::new()
            .with_completer(Box::new(DiffCompleter))
            .with_constrained();
        group.insert(Box::new(il));
        group.set_child_visible(0, false);
        Self {
            group,
            ds,
            buf_lines,
            path,
            show_numbers,
            display_title,
            cmd_active: false,
            cmdline_prefix: ':',
            sbs_mode: false,
            base_text: String::new(),
            keys: ClassKeys::new(Self::binding_class(), bindings),
        }
    }

    pub fn new_sbs(
        ds: DiffState,
        buf_content: &str,
        base_text: &str,
        path: PathBuf,
        show_numbers: bool,
        bindings: SharedBindings,
    ) -> Self {
        let mut view = Self::new(ds, buf_content, path, show_numbers, bindings);
        view.sbs_mode = true;
        view.base_text = base_text.to_string();
        view
    }

    pub fn path(&self) -> &PathBuf {
        &self.path
    }

    pub fn cursor_buf_line(&self) -> usize {
        self.ds.cursor_buf_line()
    }

    fn height(&self) -> usize {
        self.group.bounds().h() as usize
    }

    fn width(&self) -> u16 {
        self.group.bounds().w()
    }

    fn content_height(&self) -> usize {
        if self.cmd_active {
            self.height().saturating_sub(1)
        } else {
            self.height()
        }
    }

    fn activate_cmdline(&mut self) {
        self.group.set_child_visible(0, true);
        self.group.set_focused_index(0);
        self.group.select_focused();
        self.cmd_active = true;
        self.cmdline_prefix = ':';
        self.relayout_cmdline();
        self.group.mark_dirty();
    }

    fn deactivate_cmdline(&mut self) {
        if self.cmd_active {
            if let Some(child) = self.group.child_mut(0) {
                child.unselect();
            }
            self.group.set_child_visible(0, false);
            self.cmd_active = false;
            self.group.mark_dirty();
        }
    }

    fn relayout_cmdline(&mut self) {
        if !self.cmd_active {
            return;
        }
        let b = self.group.bounds();
        let y = b.h().saturating_sub(1);
        let prefix_w = 1u16;
        let input_w = b.w().saturating_sub(prefix_w);
        self.group.set_child_bounds(0, Rect::new(prefix_w, y, input_w, 1));
    }

    fn cmdline_text(&mut self) -> String {
        use txv_widgets::input_line::InputLine;
        self.group
            .child_mut(0)
            .and_then(|v| v.as_any_mut())
            .and_then(|a| a.downcast_ref::<InputLine>())
            .map(|il| il.text().to_string())
            .unwrap_or_default()
    }

    pub fn sbs_mode(&self) -> bool {
        self.sbs_mode
    }

    pub fn base_text(&self) -> &str {
        &self.base_text
    }
}

impl View for DiffView {
    delegate_group_state!(group, override { set_bounds, draw, handle, title, needs_redraw, select, unselect });

    fn title(&self) -> &str {
        &self.display_title
    }

    fn needs_redraw(&self) -> bool {
        self.group.any_dirty()
    }

    fn select(&mut self) {
        self.group.set_focused(true);
        self.group.mark_dirty();
        self.keys.focused();
    }

    fn unselect(&mut self) {
        self.group.set_focused(false);
        self.group.mark_dirty();
        self.keys.unfocused();
    }

    fn set_bounds(&mut self, r: Rect) {
        self.group.set_bounds(r);
        self.relayout_cmdline();
    }

    fn draw(&mut self) {
        if self.sbs_mode {
            self.draw_sbs();
        } else {
            self.draw_unified();
        }
        if self.cmd_active {
            let b = self.group.bounds();
            let y = b.h().saturating_sub(1);
            let style = palette().style(StyleId::StatusBar);
            self.group.buffer_mut().put(0, y, self.cmdline_prefix, style);
        }
    }

    fn handle(&mut self, event: &Event) -> HandleResult {
        if self.cmd_active {
            return self.handle_cmdline_event(event);
        }
        match event {
            Event::Key(key) => self.dispatch_key(*key),
            _ => HandleResult::Ignored,
        }
    }

    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }
}
