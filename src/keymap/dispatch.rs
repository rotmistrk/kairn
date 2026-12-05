//! `KeyDispatch` — the one path from a key to what a bound view does.

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::prelude::{HandleResult, KeyEvent};

use super::bind_target::BindTarget;
use super::class_keys::{ClassKeys, Outgoing};
use super::key_step::KeyStep;
use crate::commands::{CM_EVAL_TCL, CM_EXECUTE_COMMAND};

/// A view whose keys go through its class bindings and nowhere else.
pub trait KeyDispatch {
    /// The view's link to its class table.
    fn class_keys(&mut self) -> &mut ClassKeys;

    /// Run a class action. `Ignored` lets the key go on to a parent.
    fn run_bound_action(&mut self, name: &str, arg: Option<u16>) -> HandleResult;

    /// Put a command on the view's queue.
    fn put(&mut self, id: CommandId, data: Option<Box<dyn Any + Send>>);

    /// Look `key` up and run what it is bound to.
    fn dispatch_key(&mut self, key: KeyEvent) -> HandleResult {
        let mut out = Vec::new();
        let step = self.class_keys().step(key, &mut out);
        let result = match step {
            KeyStep::Run(BindTarget::Action { name, arg }) => self.run_bound_action(&name, arg),
            KeyStep::Run(other) => {
                out.extend(command_of(other));
                HandleResult::Consumed
            }
            KeyStep::Consumed => HandleResult::Consumed,
            KeyStep::Ignored => HandleResult::Ignored,
        };
        for (id, data) in out {
            self.put(id, data);
        }
        result
    }
}

/// The command that runs a non-action target: M-x line or Tcl script.
pub fn command_of(target: BindTarget) -> Option<Outgoing> {
    match target {
        BindTarget::Command(line) => Some((CM_EXECUTE_COMMAND, Some(Box::new(line)))),
        BindTarget::Tcl(script) => Some((CM_EVAL_TCL, Some(Box::new(script)))),
        BindTarget::Action { .. } => None,
    }
}
