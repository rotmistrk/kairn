//! MdDiagrams — what a Markdown editor tab needs to draw its diagram blocks.
//!
//! A drawn block is one picture: the opening fence line carries it (a
//! window of it, when it is taller than the pane), the other lines of the
//! block are hidden. The cursor rests on the opening line only; a block
//! opened as text shows its lines as any other text.

use std::cell::{Cell, RefCell};

use txv_edit::editor::Editor;
use txv_edit::view::LineLayout;

use super::md_diagram_cache::DiagramCache;
use super::md_diagram_paint::paint;
use super::md_diagram_shown::Shown;
use super::md_diagram_styles::DiagramStyles;
use super::md_diagram_window::Window;
use crate::glyphs::glyphs;
use crate::settings::EditorSettings;

/// Diagram state of one editor tab.
pub struct MdDiagrams {
    rendered: bool,
    /// Opening line of the block the user opened as text.
    editing: Cell<Option<usize>>,
    window: Cell<Window>,
    /// Text columns of the pane at the last draw.
    avail: Cell<usize>,
    cache: RefCell<DiagramCache>,
}

impl MdDiagrams {
    pub fn new(settings: &EditorSettings) -> Self {
        Self {
            rendered: settings.md_diagrams(),
            editing: Cell::new(None),
            window: Cell::new(Window::default()),
            avail: Cell::new(0),
            cache: RefCell::new(DiagramCache::default()),
        }
    }

    pub fn rendered(&self) -> bool {
        self.rendered
    }

    pub fn set_rendered(&mut self, rendered: bool) {
        self.rendered = rendered;
    }

    pub fn editing(&self) -> Option<usize> {
        self.editing.get()
    }

    pub fn set_editing(&self, open: Option<usize>) {
        self.editing.set(open);
    }

    pub fn window(&self) -> Window {
        self.window.get()
    }

    pub fn set_window(&self, window: Window) {
        self.window.set(window);
    }

    pub fn avail(&self) -> usize {
        self.avail.get()
    }

    /// The block at `line` if it is drawn as a picture now.
    pub fn shown_at(&self, editor: &Editor, line: usize) -> Option<Shown> {
        self.drawn_at(editor, line)
            .filter(|s| self.editing.get() != Some(s.block.open()))
    }

    /// The block at `line` that has a picture, whether it is shown or open as text.
    pub fn drawn_at(&self, editor: &Editor, line: usize) -> Option<Shown> {
        if !self.rendered {
            return None;
        }
        let mut cache = self.cache.borrow_mut();
        let revision = editor.buf().revision();
        cache.sync(revision, || editor.buf().content());
        let (block, picture) = cache.at(line)?;
        if !picture.is_drawn() {
            return None;
        }
        let canvas = picture.canvas();
        Some(Shown {
            block: *block,
            rows: canvas.height(),
            cols: canvas.width(),
        })
    }

    /// The rows of `line` when it belongs to a drawn block, `avail` columns wide.
    pub fn line_layout(&self, editor: &Editor, line: usize, avail: usize) -> Option<LineLayout> {
        self.avail.set(avail);
        let shown = self.shown_at(editor, line)?;
        if line != shown.block.open() {
            return Some(LineLayout::hidden());
        }
        let visible = Window::visible_rows(shown.rows, editor.viewport_height());
        let w = self.window.get();
        let (top, left) = if w.block() == shown.block.open() {
            (
                w.top().min(shown.rows - visible),
                w.left().min(shown.cols.saturating_sub(avail)),
            )
        } else {
            (0, 0)
        };
        let styles = DiagramStyles::from_palette();
        let cache = self.cache.borrow();
        let (_, picture) = cache.at(line)?;
        let cells = paint(picture.canvas(), (top, left), (visible, avail), &styles);
        let layout = LineLayout::new(cells).with_hidden_cursor(0);
        if editor.cursor_line() != line {
            return Some(layout);
        }
        let mark = glyphs().block_mark.chars().next().unwrap_or('|');
        Some(layout.with_gutter_mark(mark, styles.mark()))
    }

    /// "N errors, M warnings; line L: what" for the drawn block at `line`
    /// when it has problems.
    pub fn problems_at(&self, editor: &Editor, line: usize) -> Option<String> {
        self.drawn_at(editor, line)?;
        let cache = self.cache.borrow();
        let (block, picture) = cache.at(line)?;
        if picture.errors() + picture.warnings() == 0 {
            return None;
        }
        let first = picture.first_error().map_or(String::new(), |e| format!("; {e}"));
        Some(format!(
            "Diagram at line {}: {}, {}{first}",
            block.open() + 1,
            count(picture.errors(), "error"),
            count(picture.warnings(), "warning")
        ))
    }

    /// Open the block at `line` as text, or draw it again. `Err`: no diagram there.
    pub fn flip_at(&self, editor: &Editor, line: usize) -> Result<bool, String> {
        let mut cache = self.cache.borrow_mut();
        let revision = editor.buf().revision();
        cache.sync(revision, || editor.buf().content());
        let Some((block, picture)) = cache.at(line) else {
            return Err("No diagram here".to_string());
        };
        if !picture.is_drawn() {
            return Err("This diagram has nothing to draw yet".to_string());
        }
        let open = block.open();
        let as_text = self.editing.get() != Some(open);
        self.editing.set(as_text.then_some(open));
        Ok(as_text)
    }
}

/// "1 error", "2 errors".
fn count(n: usize, what: &str) -> String {
    if n == 1 {
        format!("1 {what}")
    } else {
        format!("{n} {what}s")
    }
}
