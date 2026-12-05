//! A `keymap bind` request as given by the user.

use super::bind_mode::BindMode;

/// `keymap bind [-tcl] <class> <keys> <text>`.
#[derive(Clone, Copy, Debug)]
pub struct BindSpec<'a> {
    pub(crate) class: &'a str,
    pub(crate) keys: &'a str,
    pub(crate) text: &'a str,
    pub(crate) mode: BindMode,
}

impl<'a> BindSpec<'a> {
    /// `class keys text`, resolved like M-x.
    pub fn new(class: &'a str, keys: &'a str, text: &'a str) -> Self {
        Self {
            class,
            keys,
            text,
            mode: BindMode::Auto,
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
