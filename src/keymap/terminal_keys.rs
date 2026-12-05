//! Class `terminal`: the keys of a terminal tab's scroll mode.
//!
//! Outside scroll mode every key is the program's input; in scroll mode the
//! live `terminal` bindings decide (txv `ScrollKeys`), and keys they do not
//! bind go to the program.

use txv_core::keymap::{ActionMeta, Lookup};
use txv_core::prelude::KeyEvent;
use txv_widgets::{ScrollAction, ScrollKeys};

use super::bind_target::BindTarget;
use super::shared::SharedBindings;

/// The class name.
pub const TERMINAL: &str = "terminal";

/// (name, help, action).
const ACTIONS: &[(&str, &str, ScrollAction)] = &[
    ("leave", "Leave scroll mode", ScrollAction::Leave),
    ("line-back", "One line toward older output", ScrollAction::LineBack),
    (
        "line-forward",
        "One line toward newer output",
        ScrollAction::LineForward,
    ),
    ("page-back", "One page toward older output", ScrollAction::PageBack),
    (
        "page-forward",
        "One page toward newer output",
        ScrollAction::PageForward,
    ),
    ("oldest", "The oldest line kept", ScrollAction::Oldest),
    ("newest", "The newest output", ScrollAction::Newest),
];

/// The default scroll-mode keys.
pub const TERMINAL_KEYS: &[(&str, &str)] = &[
    ("Esc", "leave"),
    ("Up", "line-back"),
    ("Down", "line-forward"),
    ("PageUp", "page-back"),
    ("PageDown", "page-forward"),
    ("Home", "oldest"),
    ("End", "newest"),
];

/// The actions of class `terminal`.
pub fn terminal_actions() -> Vec<ActionMeta> {
    ACTIONS.iter().map(|(n, h, _)| ActionMeta::new(*n, *h)).collect()
}

/// Scroll keys read from the live bindings on every key.
#[derive(Clone, Debug)]
pub struct BoundScrollKeys {
    bindings: SharedBindings,
}

impl BoundScrollKeys {
    pub fn new(bindings: SharedBindings) -> Self {
        Self { bindings }
    }
}

impl ScrollKeys for BoundScrollKeys {
    fn action(&self, key: &KeyEvent) -> Option<ScrollAction> {
        let name = self
            .bindings
            .read(|reg| match reg.class(TERMINAL).ok()?.table().lookup(&[*key]) {
                Lookup::Action(BindTarget::Action { name, .. }) => Some(name.clone()),
                _ => None,
            })
            .flatten()?;
        ACTIONS.iter().find(|(n, _, _)| *n == name).map(|(_, _, a)| *a)
    }
}
