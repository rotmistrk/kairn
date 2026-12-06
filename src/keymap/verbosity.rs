//! How much of a key label the status bar shows (`statusbar verbosity`).

use std::fmt;
use std::str::FromStr;

/// The form of a label: long (`~F1~:Help`), short (`~F1~:H`, the long one
/// when no `-short` was given) or the keys alone (`~F1~`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum LabelForm {
    #[default]
    Expanded,
    Compact,
    Abbr,
}

impl LabelForm {
    /// The next shorter form; None for the keys alone.
    pub fn shorter(self) -> Option<Self> {
        match self {
            Self::Expanded => Some(Self::Compact),
            Self::Compact => Some(Self::Abbr),
            Self::Abbr => None,
        }
    }
}

/// `statusbar verbosity`: one form for every label, or `auto` — long
/// labels that step down (lowest priority first) when the bar is narrow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Verbosity {
    #[default]
    Auto,
    Fixed(LabelForm),
}

impl Verbosity {
    /// The form every label starts at.
    pub fn start(self) -> LabelForm {
        match self {
            Self::Auto => LabelForm::Expanded,
            Self::Fixed(form) => form,
        }
    }

    /// True when labels may step down to fit.
    pub fn steps_down(self) -> bool {
        self == Self::Auto
    }
}

/// The words `statusbar verbosity` takes.
pub const VERBOSITY_WORDS: &str = "auto, expanded, compact, abbr";

impl FromStr for Verbosity {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "auto" => Ok(Self::Auto),
            "expanded" => Ok(Self::Fixed(LabelForm::Expanded)),
            "compact" => Ok(Self::Fixed(LabelForm::Compact)),
            "abbr" => Ok(Self::Fixed(LabelForm::Abbr)),
            other => Err(format!("unknown verbosity '{other}' ({VERBOSITY_WORDS})")),
        }
    }
}

impl fmt::Display for Verbosity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let word = match self {
            Self::Auto => "auto",
            Self::Fixed(LabelForm::Expanded) => "expanded",
            Self::Fixed(LabelForm::Compact) => "compact",
            Self::Fixed(LabelForm::Abbr) => "abbr",
        };
        write!(f, "{word}")
    }
}
