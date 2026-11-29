//! The arguments of `:md-sort [COLUMN] [asc|desc]`.

/// Which column to sort by and in which direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SortArgs {
    column: Option<usize>,
    descending: bool,
}

impl SortArgs {
    /// `COLUMN` counts from 1; without it the cursor's column is sorted.
    pub fn parse(arg: &str) -> Result<Self, String> {
        let mut args = Self {
            column: None,
            descending: false,
        };
        for word in arg.split_whitespace() {
            match word {
                "asc" => args.descending = false,
                "desc" => args.descending = true,
                n => args.column = Some(parse_column(n)?),
            }
        }
        Ok(args)
    }

    /// The 0-based column asked for.
    pub fn column(&self) -> Option<usize> {
        self.column
    }

    pub fn descending(&self) -> bool {
        self.descending
    }
}

fn parse_column(word: &str) -> Result<usize, String> {
    match word.parse::<usize>() {
        Ok(n) if n >= 1 => Ok(n - 1),
        _ => Err(format!("Unknown argument '{word}' (use md-sort [COLUMN] [asc|desc])")),
    }
}
