//! A `keymap bind` request as given by the user.

use super::bind_mode::BindMode;

/// `keymap bind [-tcl] <class> <keys> <text>`.
#[derive(Clone, Copy, Debug)]
pub struct BindSpec<'a> {
    pub(crate) class: &'a str,
    pub(crate) keys: &'a str,
    pub(crate) text: &'a str,
    pub(crate) mode: BindMode,
    /// `-label`: the binding's status bar label.
    pub(crate) label: Option<&'a str>,
    /// `-short`: its compact form.
    pub(crate) short: Option<&'a str>,
}

impl<'a> BindSpec<'a> {
    /// `class keys text`, resolved like M-x.
    pub fn new(class: &'a str, keys: &'a str, text: &'a str) -> Self {
        Self {
            class,
            keys,
            text,
            mode: BindMode::Auto,
            label: None,
            short: None,
        }
    }

    /// The same request with `-label`.
    pub fn with_label(self, label: &'a str) -> Self {
        Self {
            label: Some(label),
            ..self
        }
    }

    /// The same request with `-short`.
    pub fn with_short(self, short: &'a str) -> Self {
        Self {
            short: Some(short),
            ..self
        }
    }

    /// The same request with `-tcl`.
    pub fn prefer_tcl(self) -> Self {
        Self {
            mode: BindMode::PreferTcl,
            ..self
        }
    }
}
