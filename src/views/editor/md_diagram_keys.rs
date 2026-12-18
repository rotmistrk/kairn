//! Keys on a drawn diagram block: scroll its picture, step off it, open it
//! as text. The cursor never rests inside the hidden lines of a block.

use txv_core::event::{KeyCode, KeyEvent};
use txv_core::message::Message;
use txv_core::prelude::*;
use txv_edit::editor::keymap::EditorMode;
use txv_edit::editor::Editor;

use super::delegate::KairnDelegate;
use super::md_diagram_shown::Shown;
use super::md_diagram_window::{Step, Window};
use txv_widgets::CM_STATUS_MESSAGE;

/// What a key does on a drawn block.
#[derive(Clone, Copy, PartialEq, Eq)]
enum DiagramKey {
    Down(Step),
    Up(Step),
    Side(isize),
    /// Open the block as text.
    Open,
    /// The editor's own (search, `:`, `gg`, counts, ...).
    Pass,
    /// Would change text: open the block first, the key is not used.
    Edit,
}

/// Keys that go on to the editor.
const PASS_CHARS: &str = ":/?nNgGzHLM0123456789";

fn classify(key: &KeyEvent) -> DiagramKey {
    let ctrl = key.modifiers().ctrl();
    match key.code() {
        KeyCode::Enter => DiagramKey::Open,
        KeyCode::Char('j') | KeyCode::Down if !ctrl => DiagramKey::Down(Step::Line),
        KeyCode::Char('k') | KeyCode::Up if !ctrl => DiagramKey::Up(Step::Line),
        KeyCode::PageDown => DiagramKey::Down(Step::Page),
        KeyCode::PageUp => DiagramKey::Up(Step::Page),
        KeyCode::Char('f') if ctrl => DiagramKey::Down(Step::Page),
        KeyCode::Char('b') if ctrl => DiagramKey::Up(Step::Page),
        KeyCode::Char('h') | KeyCode::Left if !ctrl => DiagramKey::Side(-1),
        KeyCode::Char('l') | KeyCode::Right if !ctrl => DiagramKey::Side(1),
        KeyCode::Char(c) if !ctrl && PASS_CHARS.contains(c) => DiagramKey::Pass,
        KeyCode::Char(_) if !ctrl => DiagramKey::Edit,
        _ => DiagramKey::Pass,
    }
}

impl KairnDelegate {
    /// A key with the cursor on a drawn block (normal mode); `None`: not ours.
    pub(crate) fn handle_diagram_key(&mut self, key: &KeyEvent, editor: &mut Editor) -> Option<HandleResult> {
        if !self.is_markdown() || editor.mode() != EditorMode::Normal || editor.keymap().has_pending_key() {
            return None;
        }
        let shown = self.md_diagrams.shown_at(editor, editor.cursor_line())?;
        if editor.cursor_line() != shown.block.open() {
            return None;
        }
        match classify(key) {
            DiagramKey::Pass => None,
            DiagramKey::Open | DiagramKey::Edit => {
                self.md_diagrams.set_editing(Some(shown.block.open()));
                self.dirty = true;
                Some(HandleResult::Consumed)
            }
            DiagramKey::Down(step) => Some(self.move_picture(editor, shown, true, step)),
            DiagramKey::Up(step) => Some(self.move_picture(editor, shown, false, step)),
            DiagramKey::Side(dir) => Some(self.slide_picture(editor, shown, dir)),
        }
    }

    /// The window of the block `shown` (the start of it when it has none yet).
    fn window_of(&self, shown: &Shown) -> Window {
        let w = self.md_diagrams.window();
        if w.block() == shown.block.open() {
            w
        } else {
            Window::at(shown.block.open(), 0, 0)
        }
    }

    /// Scroll the picture; at its end go on to the line after or before the block.
    fn move_picture(&mut self, editor: &mut Editor, shown: Shown, down: bool, step: Step) -> HandleResult {
        let pane = editor.viewport_height();
        let by = Window::amount(step, pane);
        let mut w = self.window_of(&shown);
        let moved = if down {
            w.down(by, Window::max_top(shown.rows, pane))
        } else {
            w.up(by)
        };
        if moved {
            self.md_diagrams.set_window(w);
        } else {
            self.leave_block(editor, &shown, down);
        }
        self.dirty = true;
        HandleResult::Consumed
    }

    /// Scroll a wide picture sideways.
    fn slide_picture(&mut self, editor: &Editor, shown: Shown, dir: isize) -> HandleResult {
        let avail = self.md_diagrams.avail();
        let mut w = self.window_of(&shown);
        let by = Window::amount(Step::Line, avail) as isize * dir;
        w.sideways(by, shown.cols.saturating_sub(avail));
        self.md_diagrams.set_window(w);
        self.dirty = editor.cursor_line() == shown.block.open();
        HandleResult::Consumed
    }

    /// Put the cursor on the line after the block (`down`) or before it.
    fn leave_block(&mut self, editor: &mut Editor, shown: &Shown, down: bool) {
        let target = if down {
            Some(shown.block.close() + 1).filter(|t| *t < editor.buf().line_count())
        } else {
            shown.block.open().checked_sub(1)
        };
        if let Some(line) = target {
            editor.set_cursor_line(line);
            editor.set_cursor_col(0);
        }
    }

    /// After the cursor moved off `from_line`: keep it off hidden lines, put
    /// the window where the cursor came from, close a block left open as text.
    pub(crate) fn settle_diagram_cursor(&mut self, editor: &mut Editor, from_line: usize) -> bool {
        let line = editor.cursor_line();
        if let Some(open) = self.md_diagrams.editing() {
            let inside = self
                .md_diagrams
                .drawn_at(editor, line)
                .is_some_and(|s| s.block.open() == open);
            if !inside {
                self.md_diagrams.set_editing(None);
                self.dirty = true;
            }
        }
        let Some(shown) = self.md_diagrams.shown_at(editor, line) else {
            return false;
        };
        let block = shown.block;
        if line == block.open() {
            self.arrive(editor, &shown, from_line < line);
            return false;
        }
        if line.abs_diff(from_line) != 1 {
            // A jump (search, `:12`, `gg`): show the text it landed in.
            self.md_diagrams.set_editing(Some(block.open()));
            self.dirty = true;
            return false;
        }
        let down = from_line < line;
        let next = (block.close() + 1).min(editor.buf().line_count());
        let (target, from_above) = if down && next < editor.buf().line_count() {
            (next, true)
        } else {
            (block.open(), down)
        };
        editor.set_cursor_line(target);
        editor.set_cursor_col(0);
        self.arrive(editor, &shown, from_above);
        true
    }

    /// The cursor reached the block `shown`: show its start (from above) or end.
    fn arrive(&mut self, editor: &Editor, shown: &Shown, from_above: bool) {
        let open = shown.block.open();
        if editor.cursor_line() != open {
            return;
        }
        let top = if from_above {
            0
        } else {
            Window::max_top(shown.rows, editor.viewport_height())
        };
        self.md_diagrams.set_window(Window::at(open, top, 0));
        self.dirty = true;
        if let Some(text) = self.md_diagrams.problems_at(editor, open) {
            self.emit(CM_STATUS_MESSAGE, Some(Box::new(Message::warn("diagram", text))));
        }
    }
}
