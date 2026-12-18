//! One cell of a drawn diagram.

/// What a cell is part of; the editor maps roles to palette styles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Role {
    #[default]
    Blank,
    /// Box borders (participants, notes, nodes).
    Frame,
    /// Text inside a box.
    Text,
    /// A lifeline.
    Lane,
    /// A message or connector line.
    Line,
    /// An arrow head.
    Head,
    /// A label on a line.
    Label,
    /// Text of a note.
    Note,
}

/// A character and its role. A wide character is followed by a cell holding
/// [`Cell::CONTINUATION`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub(crate) ch: char,
    pub(crate) role: Role,
}

impl Cell {
    /// The cell right of a wide character: it draws nothing.
    pub const CONTINUATION: char = '\0';

    pub const BLANK: Cell = Cell {
        ch: ' ',
        role: Role::Blank,
    };

    pub fn new(ch: char, role: Role) -> Self {
        Self { ch, role }
    }

    pub fn ch(&self) -> char {
        self.ch
    }

    pub fn role(&self) -> Role {
        self.role
    }
}
