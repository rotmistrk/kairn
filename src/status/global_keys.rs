//! `GlobalKeysView` — runs the keys of class `global`, before any view.
//!
//! It sits in the status bar (which sees keys first) and has no width: the
//! key labels (`KeysView`) show the keys.

use std::any::Any;

use txv_core::command_registry;
use txv_core::event::CommandId;
use txv_core::keymap::KeySeq;
use txv_core::message::Message;
use txv_core::prelude::*;
use txv_widgets::CM_STATUS_MESSAGE;

use crate::keymap::{ClassKeys, KeyContext, KeyDispatch, SharedBindings, GLOBAL};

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

impl GlobalKeysView {
    /// A local key of an active view class runs there, not here
    /// (`keymap bind ... -local`, e.g. C-p in vim insert mode).
    fn view_claims(&self, key: KeyEvent) -> bool {
        if self.keys.is_pending() {
            return false;
        }
        let classes = self
            .keys
            .bindings()
            .context(|c| c.view_classes().to_vec())
            .unwrap_or_default();
        let seq = KeySeq::from_keys(&[key]);
        self.keys
            .bindings()
            .read(|reg| classes.iter().any(|c| reg.class(c).is_ok_and(|cb| cb.is_local(&seq))))
            .unwrap_or(false)
    }
}

impl View for GlobalKeysView {
    delegate_view_state!(state);

    fn draw(&mut self) {}

    fn handle(&mut self, event: &Event) -> HandleResult {
        if let Event::Key(_) = event {
            self.keys.bindings().context_mut(KeyContext::touch_key);
        }
        match event {
            Event::Key(key) if self.view_claims(*key) => HandleResult::Ignored,
            Event::Key(key) => self.dispatch_key(*key),
            _ => HandleResult::Ignored,
        }
    }
}
