//! The actions of class `welcome` (the start tab).

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{ActionMeta, KeyBound};
use txv_core::prelude::*;

use super::WelcomeView;
use crate::commands::CM_COMMAND_MODE;
use crate::keymap::{action_metas, run_view_action, ClassKeys, KeyDispatch, ViewAction};

const ACTIONS: &[ViewAction<WelcomeView>] = &[("command-line", "Open the M-x command line", |v| {
    v.state.put_command(CM_COMMAND_MODE, None)
})];

const DEFAULT_KEYS: &[(&str, &str)] = &[(":", "command-line")];

impl KeyBound for WelcomeView {
    fn binding_class() -> &'static str {
        "welcome"
    }

    fn actions() -> Vec<ActionMeta> {
        action_metas(ACTIONS)
    }

    fn default_keys() -> &'static [(&'static str, &'static str)] {
        DEFAULT_KEYS
    }

    fn run_action(&mut self, action: &str) -> HandleResult {
        run_view_action(ACTIONS, self, action)
    }
}

impl KeyDispatch for WelcomeView {
    fn class_keys(&mut self) -> &mut ClassKeys {
        &mut self.keys
    }

    fn run_bound_action(&mut self, name: &str, _arg: Option<u16>) -> HandleResult {
        self.run_action(name)
    }

    fn put(&mut self, id: CommandId, data: Option<Box<dyn Any + Send>>) {
        self.state.put_command(id, data);
    }
}
