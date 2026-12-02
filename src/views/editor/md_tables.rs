//! MdTables — what a Markdown editor tab needs to draw its pipe tables.
//!
//! Holds whether tables are drawn rendered (frames, wrapped cells) or
//! raw, and the layouts cache. The editor view asks `line_layout` for
//! every line it draws; lines outside tables get None and are drawn as
//! text.

use std::cell::{Cell, RefCell};

use txv_edit::editor::keymap::EditorMode;
use txv_edit::editor::Editor;
use txv_edit::view::delegate::CursorRender;
use txv_edit::view::LineLayout;

use super::md_col_select::ColSelect;
use crate::app_palette::app_palette;
use crate::md_table::column_clip::ColumnClip;
use crate::md_table::frame::Frame;
use crate::md_table::table_cache::TableCache;
use crate::md_table::table_paint::{paint_line, CursorPaint, PaintCtx};
use crate::md_table::table_styles::TableStyles;
use crate::settings::EditorSettings;

/// Rendered-table state of one editor tab.
pub struct MdTables {
    rendered: bool,
    pub(super) min_col: usize,
    pub(super) cache: RefCell<TableCache>,
    /// Width of the pane at the last draw.
    pub(super) avail: Cell<usize>,
    /// Screen column `j`/`k` keep aiming for over a run of moves.
    pub(super) aim: Cell<Option<usize>>,
    /// Column whose left line is marked red: a second Backspace merges it.
    merge: Option<usize>,
    /// Ctrl-V was pressed: the next `|` is text.
    literal: bool,
    /// Columns selected with Ctrl-V.
    col_select: Option<ColSelect>,
    /// The last columns yanked or deleted.
    clip: Option<ColumnClip>,
}

impl MdTables {
    pub fn new(settings: &EditorSettings) -> Self {
        Self {
            rendered: settings.md_tables(),
            min_col: settings.md_table_min_col(),
            cache: RefCell::new(TableCache::default()),
            avail: Cell::new(0),
            aim: Cell::new(None),
            merge: None,
            literal: false,
            col_select: None,
            clip: None,
        }
    }

    /// Forget the column vertical moves aimed for.
    pub fn clear_aim(&self) {
        self.aim.set(None);
    }

    pub(crate) fn col_select(&self) -> Option<ColSelect> {
        self.col_select
    }

    pub(crate) fn set_col_select(&mut self, select: Option<ColSelect>) {
        self.col_select = select;
    }

    pub(crate) fn clip(&self) -> Option<&ColumnClip> {
        self.clip.as_ref()
    }

    pub(crate) fn set_clip(&mut self, clip: Option<ColumnClip>) {
        self.clip = clip;
    }

    pub fn merge_mark(&self) -> Option<usize> {
        self.merge
    }

    pub fn set_merge_mark(&mut self, col: Option<usize>) {
        self.merge = col;
    }

    pub fn literal(&self) -> bool {
        self.literal
    }

    pub fn set_literal(&mut self, literal: bool) {
        self.literal = literal;
    }

    pub fn rendered(&self) -> bool {
        self.rendered
    }

    pub fn set_rendered(&mut self, rendered: bool) {
        self.rendered = rendered;
    }

    /// The rows of line `line` if it is in a table, for a pane `avail`
    /// columns wide.
    pub fn line_layout(&self, editor: &Editor, line: usize, avail: usize, cursor: &CursorRender) -> Option<LineLayout> {
        self.avail.set(avail);
        let mut cache = self.cache.borrow_mut();
        let revision = editor.buf().revision();
        cache.sync(revision, avail, self.min_col, || editor.buf().content());
        let first = cache.table_start(line)?;
        let focus = self.focus(&mut cache, editor, first);
        let x_off = cache.window(first, focus);
        let layout = cache.layout(first)?;
        Some(paint_line(
            layout,
            line - first,
            &paint_ctx(editor, line, cursor, x_off, avail)
                .with_merge_mark(focus.and(self.merge))
                .with_columns(self.col_select.filter(|c| c.first() == first).map(|c| c.range())),
        ))
    }

    /// The cursor's cell in the table at `first`, if the cursor is in that
    /// table: (left border of the cell, the cursor's column), in table columns.
    fn focus(&self, cache: &mut TableCache, editor: &Editor, first: usize) -> Option<(usize, usize)> {
        let (line, col) = (editor.cursor_line(), editor.cursor_col());
        let range = cache.table_range(first)?;
        if !range.contains(&line) {
            return None;
        }
        let layout = cache.layout(first)?;
        Some((
            layout.cell_border(line - first, col),
            layout.locate(line - first, col).1,
        ))
    }
}

fn paint_ctx(editor: &Editor, line: usize, cursor: &CursorRender, x_off: usize, avail: usize) -> PaintCtx {
    let cursor_style = match cursor {
        CursorRender::Software(style) => *style,
        _ => app_palette().editor().cursor(),
    };
    let ctx = PaintCtx::new(TableStyles::from_palette(cursor_style), Frame::detect())
        .with_window(x_off, avail)
        .with_selected(in_visual_selection(editor, line))
        .with_chars(stream_selection(editor, line));
    if line != editor.cursor_line() {
        return ctx;
    }
    let col = editor.cursor_col();
    match cursor {
        CursorRender::Software(_) => ctx.with_cursor(CursorPaint::Software(col)),
        CursorRender::Hardware => ctx.with_cursor(CursorPaint::Hardware(col)),
        CursorRender::None => ctx,
    }
}

/// The characters of a stream (`v`) selection on `line`: first and last
/// file column. A selection in a table stays inside one cell, so it is on
/// one line; anything else is not painted here.
fn stream_selection(editor: &Editor, line: usize) -> Option<(usize, usize)> {
    if editor.mode() != EditorMode::Visual {
        return None;
    }
    let (anchor_line, anchor_col) = editor.visual_anchor()?;
    let (cursor_line, cursor_col) = (editor.cursor_line(), editor.cursor_col());
    if anchor_line != line || cursor_line != line {
        return None;
    }
    Some((anchor_col.min(cursor_col), anchor_col.max(cursor_col)))
}

/// True when `line` is inside a line-wise (`V`) selection. A stream (`v`)
/// selection inside a cell is not painted over the whole row.
fn in_visual_selection(editor: &Editor, line: usize) -> bool {
    if editor.mode() != EditorMode::VisualLine {
        return false;
    }
    let Some((anchor, _)) = editor.visual_anchor() else {
        return false;
    };
    let cursor = editor.cursor_line();
    (anchor.min(cursor)..=anchor.max(cursor)).contains(&line)
}
