//! What a column holds, for alignment when its delimiter has no colon.
//!
//! Numbers: an optional sign, an optional `$`, digits (optionally grouped
//! with commas), and for decimals a `.` and digits: `42`, `-7`, `$1,200`,
//! `$4.50`, `-0.125`, `.5`. A column is numeric when every non-empty
//! cell is a number; one text cell (`n/a`) makes it text.

/// The content type of a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnKind {
    Text,
    /// Whole numbers: aligned right.
    Integer,
    /// At least one decimal: aligned on the `.`. `int` is the widest part
    /// before the point, `frac` the widest part from the point on.
    Decimal {
        int: usize,
        frac: usize,
    },
}

impl ColumnKind {
    /// The kind of a column with these cells.
    pub fn of<'a>(cells: impl Iterator<Item = &'a str>) -> Self {
        let mut any = false;
        let mut decimal = false;
        let (mut int, mut frac) = (0, 0);
        for cell in cells.filter(|c| !c.is_empty()) {
            let Some((i, f)) = number_parts(cell) else {
                return Self::Text;
            };
            any = true;
            decimal |= !f.is_empty();
            int = int.max(i.chars().count());
            frac = frac.max(f.chars().count());
        }
        match (any, decimal) {
            (false, _) => Self::Text,
            (true, false) => Self::Integer,
            (true, true) => Self::Decimal { int, frac },
        }
    }
}

/// (part before the point, part from the point on) of a number.
pub fn number_parts(cell: &str) -> Option<(&str, &str)> {
    let (int, frac) = match cell.find('.') {
        Some(dot) => cell.split_at(dot),
        None => (cell, ""),
    };
    let int_ok = is_integer_part(int, !frac.is_empty());
    let frac_ok = frac.is_empty() || (frac.len() > 1 && frac[1..].chars().all(|c| c.is_ascii_digit()));
    (int_ok && frac_ok).then_some((int, frac))
}

/// Sign, `$`, digits with optional comma groups. The digits may be empty
/// only before a fraction (`.5`, `$.99`).
fn is_integer_part(s: &str, has_frac: bool) -> bool {
    let s = s.strip_prefix(['-', '+']).unwrap_or(s);
    let s = s.strip_prefix('$').unwrap_or(s);
    if s.is_empty() {
        return has_frac;
    }
    let groups: Vec<&str> = s.split(',').collect();
    let digits = |g: &str| !g.is_empty() && g.chars().all(|c| c.is_ascii_digit());
    match groups.as_slice() {
        [one] => digits(one),
        [first, rest @ ..] => digits(first) && first.len() <= 3 && rest.iter().all(|g| g.len() == 3 && digits(g)),
        [] => false,
    }
}
