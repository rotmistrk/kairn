//! KairnDelegate — EditorViewDelegate for kairn IDE integration.

use std::mem;
use std::path::PathBuf;

use txv_core::event::{CommandId, KeyEvent};
use txv_core::prelude::*;
use txv_edit::editor::{Editor, EditorAction};
use txv_edit::view::delegate::{EditorViewDelegate, LineDecoration};
use txv_edit::view::LineLayout;

use crate::app_palette::app_palette;
use crate::blame::SharedBlame;
use crate::buffer_store::BufferStore;
use crate::completer::AppCompleter;
use crate::gutter_signs::GutterSign;
use crate::lsp::diagnostics::Diagnostic;
use crate::lsp::requests::CompletionItem;
use crate::scripting::hooks::HookEvent;
use crate::settings::EditorSettings;

use super::delegate_diff::{diag_marker_style, diag_underline_style};
use super::typed_key::TypedKey;

/// Kairn's delegate: holds IDE state, provides draw info and event hooks.
pub struct KairnDelegate {
    pub(crate) settings: EditorSettings,
    pub(crate) root_dir: PathBuf,
    pub(crate) path: PathBuf,
    pub(crate) file_ext: String,
    pub(crate) display_title: String,
    pub(crate) store: Box<dyn BufferStore>,
    pub(crate) disk_mtime: Option<std::time::SystemTime>,
    pub(crate) last_edit_tick: u64,
    pub(crate) current_tick: u64,
    pub(crate) eviction_close: bool,
    pub(crate) buffer_id: Option<crate::buffer_registry::BufferId>,
    pub(crate) view_id: txv_core::view::ViewId,
    // IDE state
    pub(crate) diagnostics: Option<Vec<Diagnostic>>,
    pub(crate) blame_state: Option<SharedBlame>,
    pub(crate) completion_items: Vec<CompletionItem>,
    pub(crate) completion_visible: bool,
    pub(crate) completion_selected: usize,
    pub(crate) gutter_signs: Vec<(usize, GutterSign)>,
    pub(crate) highlight_word: Option<(usize, usize, usize)>,
    pub(crate) diff_state: Option<super::diff_model::DiffState>,
    pub(crate) command_list: crate::completer::CommandList,
    /// Commands to emit after hook returns (delegate can't reach the view's sink).
    pub(crate) pending_commands: Vec<(u16, Option<Box<dyn std::any::Any + Send>>)>,
    pub(crate) pending_broadcasts: Vec<(u16, Option<Box<dyn std::any::Any + Send>>)>,
    pub(crate) dirty: bool,
    pub(crate) save_requested: bool,
    pub(crate) force_close: bool,
    pub(crate) pending_diff: Option<String>,
    pub(crate) pending_revert: bool,
    pub(crate) pending_nodiff: bool,
    pub(crate) search_hist: Option<txv_core::shared_history::SharedHistory>,
    pub(crate) cmd_hist: Option<txv_core::shared_history::SharedHistory>,
    /// Secret display mode (M-b cycles through fancy alphabets).
    pub(crate) fancy_alpha: crate::fancy_alpha::FancyAlpha,
    /// Rendered Markdown tables.
    pub(crate) md_tables: super::md_tables::MdTables,
    /// Diagram blocks drawn as pictures.
    pub(crate) md_diagrams: super::md_diagrams::MdDiagrams,
    /// The live key bindings (the editor's keymap and the table keys read them).
    pub(crate) bindings: crate::keymap::SharedBindings,
    /// This editor's classes are in the key context (it has the focus).
    pub(crate) keys_published: bool,
    /// The character the last key types or deletes (hook events).
    pub(crate) typed: Option<TypedKey>,
}

impl EditorViewDelegate for KairnDelegate {
    fn extra_gutter_width(&self) -> u16 {
        if !self.settings.number || !self.settings.gutter_signs {
            return self.blame_width();
        }
        2 + self.blame_width()
    }

    fn gutter_sign(&self, line: usize) -> Option<(char, Style)> {
        if !self.show_gutter_signs() {
            return None;
        }
        let app = app_palette();
        self.gutter_signs
            .iter()
            .find(|(l, _)| *l == line)
            .map(|(_, s)| match s {
                GutterSign::Added => ('▎', app.diff().added()),
                GutterSign::Modified => ('▎', app.git().modified()),
                GutterSign::Deleted => ('▸', app.diff().deleted()),
            })
    }

    fn gutter_sign_right(&self, line: usize) -> Option<(char, Style)> {
        if !self.show_gutter_signs() {
            return None;
        }
        let sev = self.diagnostic_severity_at(line)?;
        Some(('●', diag_marker_style(sev)))
    }

    fn extra_style(&self, line: usize, col: usize) -> Option<Style> {
        let diags = self.diagnostics.as_ref()?;
        for d in diags {
            if d.line == line && col >= d.col_start && col < d.col_end {
                return Some(diag_underline_style(d.severity));
            }
        }
        None
    }

    fn line_decorations(&self, _line: usize) -> &[LineDecoration] {
        &[]
    }

    fn highlight_match_style(&self) -> Style {
        app_palette().editor().highlight_match()
    }

    fn highlight_other_bg(&self) -> Color {
        app_palette().editor().highlight_other().bg()
    }

    fn matchparen_style(&self) -> Style {
        app_palette().editor().matchparen()
    }

    fn has_line_layouts(&self) -> bool {
        self.has_markdown_layouts()
    }

    fn line_layout(&self, editor: &Editor, line: usize, avail: usize) -> Option<LineLayout> {
        self.markdown_line_layout(editor, line, avail)
    }

    fn cursor_render(&self, mode: txv_edit::editor::keymap::EditorMode) -> txv_edit::view::delegate::CursorRender {
        use crate::settings::CursorStyle;
        use txv_edit::editor::keymap::EditorMode;
        use txv_edit::view::delegate::CursorRender;
        let style = match mode {
            EditorMode::Insert => self.settings.cursor_insert,
            _ => self.settings.cursor_normal,
        };
        match style {
            CursorStyle::Software => CursorRender::Software(app_palette().editor().cursor()),
            _ => CursorRender::Hardware,
        }
    }

    fn on_tick(&mut self, editor: &mut Editor, tick: u64) -> HandleResult {
        self.handle_tick(editor, tick)
    }

    fn on_command(
        &mut self,
        id: CommandId,
        data: &Option<Box<dyn std::any::Any + Send>>,
        editor: &mut Editor,
    ) -> HandleResult {
        self.handle_command_event(id, data, editor)
    }

    fn on_paste(&mut self, text: &str, _editor: &mut Editor) -> HandleResult {
        self.hook(HookEvent::Paste, text);
        // Let the default EditorView::handle_paste handle this properly.
        // It handles insert mode (char-by-char with newlines) and normal mode
        // (yank + paste) correctly. Kairn just needs to mark dirty.
        self.last_edit_tick = u64::MAX;
        self.clear_diagnostics();
        self.dirty = true;
        HandleResult::Ignored
    }

    fn on_key_pre(&mut self, key: &KeyEvent, editor: &mut Editor) -> Option<HandleResult> {
        self.typed = TypedKey::of(key, editor);
        // Secret: M-b (or ∫ on macOS) cycles fancy alphabet display
        if (key.code() == KeyCode::Char('b') && key.modifiers().alt()) || key.code() == KeyCode::Char('∫') {
            self.fancy_alpha = self.fancy_alpha.next();
            self.dirty = true;
            return Some(HandleResult::Consumed);
        }
        if self.highlight_word.is_some() {
            self.highlight_word = None;
            self.dirty = true;
        }
        if let Some(r) = self.handle_diff_key(key) {
            return Some(r);
        }
        if let Some(r) = self.handle_completion_key(key, editor) {
            return Some(r);
        }
        if let Some(r) = self.handle_diagram_key(key, editor) {
            return Some(r);
        }
        self.handle_table_key(key, editor)
    }

    fn settle_cursor(&mut self, editor: &mut Editor, from_line: usize) -> bool {
        self.settle_diagram_cursor(editor, from_line)
    }

    fn on_action(&mut self, _action: &EditorAction) -> bool {
        false
    }

    fn on_action_post(&mut self, action: &EditorAction, editor: &Editor) {
        self.handle_action_post(action, editor);
        self.typing_hooks(action, editor);
    }

    fn on_cursor_moved(&mut self, editor: &Editor) {
        use crate::commands::CM_CURSOR_MOVED;
        use txv_widgets::CursorPos;
        let pos = CursorPos::new((editor.cursor_line() + 1) as u32, (editor.cursor_col() + 1) as u32);
        self.emit(CM_CURSOR_MOVED, Some(Box::new(pos)));
        self.cursor_hooks(editor);
    }

    fn on_mode_changed(
        &mut self,
        old: txv_edit::editor::keymap::EditorMode,
        new: txv_edit::editor::keymap::EditorMode,
        _editor: &Editor,
    ) {
        use crate::commands::CM_MODE_CHANGED;
        use crate::status_items::mode_indicator;
        self.emit(CM_MODE_CHANGED, Some(Box::new(mode_indicator(new).to_string())));
        self.mode_key_classes(new);
        self.mode_hooks(old, new);
    }

    fn on_focus(&mut self, editor: &Editor) {
        self.publish_key_classes(editor.mode());
    }

    fn on_blur(&mut self, editor: &Editor) {
        self.withdraw_key_classes(editor.mode());
    }

    fn title(&self, _editor: &Editor) -> Option<&str> {
        Some(&self.display_title)
    }

    fn can_close(&self, editor: &Editor) -> Option<CloseResult> {
        if !editor.buf().is_modified() {
            return Some(CloseResult::Ok);
        }
        if self.settings.autosave {
            return Some(CloseResult::Ok);
        }
        Some(CloseResult::Denied("unsaved changes".to_string()))
    }

    fn needs_redraw(&self, _editor: &Editor) -> bool {
        self.dirty
    }

    fn transform_char(&self, ch: char) -> char {
        self.fancy_alpha.remap(ch)
    }

    fn supports_downcast() -> bool {
        true
    }

    fn cmdline_completer(&self) -> Option<Box<dyn txv_core::complete::Completer>> {
        Some(Box::new(AppCompleter::new(
            self.root_dir.clone(),
            self.command_list.clone(),
        )))
    }

    fn search_history(&self) -> Option<txv_core::shared_history::SharedHistory> {
        self.search_hist.clone()
    }

    fn command_history(&self) -> Option<txv_core::shared_history::SharedHistory> {
        self.cmd_hist.clone()
    }

    fn drain_commands(&mut self) -> Vec<(u16, Option<Box<dyn std::any::Any + Send>>)> {
        mem::take(&mut self.pending_commands)
    }

    fn drain_broadcasts(&mut self) -> Vec<(u16, Option<Box<dyn std::any::Any + Send>>)> {
        mem::take(&mut self.pending_broadcasts)
    }
}
