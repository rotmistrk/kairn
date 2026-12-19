//! The colours of a drawn diagram, from the current palette.

use txv_core::cell::{Attrs, Style};
use txv_core::palette::{palette, StyleId};

use crate::diagram::cell::Role;
use crate::diagram::span::TokenRole;

/// A style for each part of a diagram picture.
#[derive(Debug, Clone, Copy)]
pub struct DiagramStyles {
    frame: Style,
    text: Style,
    lane: Style,
    head: Style,
    label: Style,
    note: Style,
    mark: Style,
}

impl DiagramStyles {
    pub fn from_palette() -> Self {
        let pal = palette();
        Self {
            frame: pal.style(StyleId::Border),
            text: pal.style(StyleId::Bright).with_attrs(Attrs::default().bold()),
            lane: pal.style(StyleId::Separator),
            head: pal.style(StyleId::StateInfo),
            label: pal.style(StyleId::Text),
            note: pal.style(StyleId::StateHint),
            mark: pal.style(StyleId::StateInfo),
        }
    }

    /// The style of a cell with `role`.
    pub fn of(&self, role: Role) -> Style {
        match role {
            Role::Blank => Style::default(),
            Role::Frame | Role::Line => self.frame,
            Role::Text => self.text,
            Role::Lane => self.lane,
            Role::Head => self.head,
            Role::Label => self.label,
            Role::Note => self.note,
        }
    }

    /// The colour of a token of diagram text shown as text.
    pub fn token(&self, role: TokenRole) -> Style {
        let pal = palette();
        match role {
            TokenRole::Keyword => pal.style(StyleId::StateInfo),
            TokenRole::Name => pal.style(StyleId::Bright),
            TokenRole::Arrow => pal.style(StyleId::StateWarning),
            TokenRole::Label => pal.style(StyleId::StateSuccess),
            TokenRole::Comment => pal.style(StyleId::Dim),
        }
    }

    /// The gutter mark of the block the cursor is on.
    pub fn mark(&self) -> Style {
        self.mark
    }
}
