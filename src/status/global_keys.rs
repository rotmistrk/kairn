//! `GlobalKeysView` — runs the keys of class `global`, before any view.
//!
//! It sits in the status bar (which sees keys first) and has no width: the
//! labels (`BoundLabel`) and the sequence hint (`KeyHintView`) show things.

use std::any::Any;

use txv_core::command_registry;
use txv_core::event::CommandId;
use txv_core::message::Message;
use txv_core::prelude::*;
use txv_widgets::CM_STATUS_MESSAGE;

use crate::keymap::{ClassKeys, KeyDispatch, SharedBindings, GLOBAL};

/// The dispatcher of the `global` bindings.
pub struct GlobalKeysView {
    state: ViewState,
    keys: ClassKeys,
}

impl GlobalKeysView {
    pub fn new(bindings: SharedBindings) -> Self {
        let mut state = ViewState::new(ViewOptions::default().with_preprocess());
        state.set_bounds(Rect::new(0, 0, 0, 1));
        Self {
            state,
            keys: ClassKeys::new(GLOBAL, bindings),
        }
    }
}

impl KeyDispatch for GlobalKeysView {
    fn class_keys(&mut self) -> &mut ClassKeys {
        &mut self.keys
    }

    /// A `global` action is a registered command; the number is its data.
    fn run_bound_action(&mut self, name: &str, arg: Option<u16>) -> HandleResult {
        let Some((id, _)) = command_registry::find(name) else {
            let msg = Message::error("keys", format!("no command '{name}'"));
            self.put(CM_STATUS_MESSAGE, Some(Box::new(msg)));
            return HandleResult::Consumed;
        };
        let data = arg.map(|n| Box::new(n) as Box<dyn Any + Send>);
        self.put(id, data);
        HandleResult::Consumed
    }

    fn put(&mut self, id: CommandId, data: Option<Box<dyn Any + Send>>) {
        self.state.put_command(id, data);
    }
}

impl View for GlobalKeysView {
    delegate_view_state!(state);

    fn draw(&mut self) {}

    fn handle(&mut self, event: &Event) -> HandleResult {
        match event {
            Event::Key(key) => self.dispatch_key(*key),
            _ => HandleResult::Ignored,
        }
    }
}
