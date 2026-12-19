//! What sits at an end of an arrow.

/// The mark at one end of an arrow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PartialOrd, Ord)]
pub enum Mark {
    /// The line just meets the box.
    #[default]
    None,
    /// An arrow head.
    Arrow,
    /// A hollow triangle (inheritance, realization).
    Triangle,
    /// A filled diamond (composition).
    Diamond,
    /// A hollow diamond (aggregation).
    OpenDiamond,
    /// A circle (`--o`).
    Circle,
    /// A cross (`--x`).
    Cross,
}

/// Which way the end points (into the box it touches).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toward {
    Down,
    Up,
    Right,
    Left,
}

impl Mark {
    /// The character for this mark pointing `toward`; `None` for no mark.
    pub fn ch(self, toward: Toward) -> Option<char> {
        let pointed = |down, up, right, left| match toward {
            Toward::Down => down,
            Toward::Up => up,
            Toward::Right => right,
            Toward::Left => left,
        };
        match self {
            Self::None => None,
            Self::Arrow => Some(pointed('▼', '▲', '▶', '◀')),
            Self::Triangle => Some(pointed('▽', '△', '▷', '◁')),
            Self::Diamond => Some('◆'),
            Self::OpenDiamond => Some('◇'),
            Self::Circle => Some('○'),
            Self::Cross => Some('✕'),
        }
    }
}
