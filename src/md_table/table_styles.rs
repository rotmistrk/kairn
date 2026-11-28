//! TableStyles — the colors of a rendered table.

use txv_core::cell::{Attrs, Style};
use txv_core::palette::{palette, StyleId};

/// Styles for the parts of a rendered table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableStyles {
    frame: Style,
    header: Style,
    body: Style,
    selected: Style,
    mark: Style,
    merge: Style,
    cursor: Style,
}

impl TableStyles {
    /// From the current palette. `cursor` is the style of the character
    /// under a software cursor.
    pub fn from_palette(cursor: Style) -> Self {
        let pal = palette();
        let body = Style::default();
        Self {
            frame: pal.style(StyleId::Border),
            header: body.with_attrs(Attrs::default().bold()),
            body,
            selected: body.with_bg(pal.style(StyleId::VisualSelection).bg()),
            mark: pal.style(StyleId::Dim),
            merge: pal.style(StyleId::StateError),
            cursor,
        }
    }

    pub fn frame(&self) -> Style {
        self.frame
    }

    pub fn header(&self) -> Style {
        self.header
    }

    pub fn body(&self) -> Style {
        self.body
    }

    /// Text in a line inside the visual selection.
    pub fn selected(&self) -> Style {
        self.selected
    }

    /// The continuation mark of a cut word.
    pub fn mark(&self) -> Style {
        self.mark
    }

    /// A column line waiting for a second Backspace to merge columns.
    pub fn merge(&self) -> Style {
        self.merge
    }

    pub fn cursor(&self) -> Style {
        self.cursor
    }
}
