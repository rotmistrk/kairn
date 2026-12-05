//! Where the actions of a binding class come from.

use txv_core::command_registry;
use txv_core::keymap::ActionMeta;

/// The actions a class offers to bindings.
#[derive(Clone, Debug)]
pub enum ActionSource {
    /// The registered commands (class `global`); they take an optional
    /// number, e.g. `focus-panel 0`, `activate-tab 3`.
    Commands,
    /// A view's own actions (`KeyBound::actions`); they take no argument.
    View(Vec<ActionMeta>),
}

impl ActionSource {
    pub fn actions(&self) -> Vec<ActionMeta> {
        match self {
            Self::Commands => command_registry::all()
                .into_iter()
                .map(|(_, meta)| ActionMeta::new(meta.name(), meta.help()))
                .collect(),
            Self::View(actions) => actions.clone(),
        }
    }

    pub fn has(&self, name: &str) -> bool {
        match self {
            Self::Commands => command_registry::find(name).is_some(),
            Self::View(actions) => actions.iter().any(|a| a.name() == name),
        }
    }

    /// The help text of an action, if it is one.
    pub fn description(&self, name: &str) -> Option<String> {
        match self {
            Self::Commands => command_registry::find(name).map(|(_, m)| m.help().to_string()),
            Self::View(actions) => actions
                .iter()
                .find(|a| a.name() == name)
                .map(|a| a.description().to_string()),
        }
    }

    /// True when actions take a number argument.
    pub fn takes_number(&self) -> bool {
        matches!(self, Self::Commands)
    }
}
