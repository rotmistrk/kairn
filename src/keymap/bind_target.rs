//! What a key binding runs.

use std::fmt;

/// The target of a binding, resolved (and so checked) when it is bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BindTarget {
    /// An action of the binding class. For `global` the actions are the
    /// registered commands; some take a number (`focus-panel 0`).
    Action { name: String, arg: Option<u16> },
    /// A command line run like M-x: kairn commands first, then Tcl.
    Command(String),
    /// A Tcl script (`keymap bind -tcl`): runs in Tcl even when a kairn
    /// command has the same name.
    Tcl(String),
}

impl BindTarget {
    /// An action without argument.
    pub fn action(name: &str) -> Self {
        Self::Action {
            name: name.to_string(),
            arg: None,
        }
    }

    /// True when this runs the class action `name`.
    pub fn is_action(&self, name: &str) -> bool {
        matches!(self, Self::Action { name: n, .. } if n == name)
    }
}

impl fmt::Display for BindTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Action { name, arg: Some(n) } => write!(f, "{name} {n}"),
            Self::Action { name, arg: None } => write!(f, "{name}"),
            Self::Command(line) => write!(f, "{line}"),
            Self::Tcl(script) => write!(f, "-tcl {script}"),
        }
    }
}
