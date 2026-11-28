//! Column alignment from the delimiter row (`---`, `:--`, `--:`, `:-:`).

/// How a column is aligned. `Default` (plain `---`) lets the content
/// decide: numbers right or on the decimal point, text left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Default,
    Left,
    Center,
    Right,
}

impl Align {
    /// The alignment of one delimiter cell, or None when it is not one
    /// (it needs at least one `-` and only `-` between optional colons).
    pub fn parse(cell: &str) -> Option<Self> {
        let left = cell.starts_with(':');
        let right = cell.len() > 1 && cell.ends_with(':');
        let dashes = &cell[usize::from(left)..cell.len() - usize::from(right)];
        if dashes.is_empty() || !dashes.chars().all(|c| c == '-') {
            return None;
        }
        Some(match (left, right) {
            (false, false) => Self::Default,
            (true, false) => Self::Left,
            (false, true) => Self::Right,
            (true, true) => Self::Center,
        })
    }

    /// The delimiter cell for a column `width` wide (at least 3).
    pub fn delimiter(self, width: usize) -> String {
        let width = width.max(3);
        match self {
            Self::Default => "-".repeat(width),
            Self::Left => format!(":{}", "-".repeat(width - 1)),
            Self::Right => format!("{}:", "-".repeat(width - 1)),
            Self::Center => format!(":{}:", "-".repeat(width - 2)),
        }
    }
}
