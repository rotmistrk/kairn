//! `ClassKeys` — a view's link to the live bindings of its class.

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{format_key, Feed, KeyPending, KeySeq};
use txv_core::message::Message;
use txv_core::prelude::{KeyCode, KeyEvent};
use txv_widgets::CM_STATUS_MESSAGE;

use super::bind_target::BindTarget;
use super::key_step::KeyStep;
use super::shared::SharedBindings;
use crate::commands::CM_KEY_HINT;

/// A command a view should put on its queue.
pub type Outgoing = (CommandId, Option<Box<dyn Any + Send>>);

/// Reads the class table on every key, so rebinding applies at once.
#[derive(Clone, Debug)]
pub struct ClassKeys {
    class: &'static str,
    bindings: SharedBindings,
    pending: KeyPending,
}

impl ClassKeys {
    pub fn new(class: &'static str, bindings: SharedBindings) -> Self {
        Self {
            class,
            bindings,
            pending: KeyPending::new(),
        }
    }

    pub fn class(&self) -> &'static str {
        self.class
    }

    pub fn bindings(&self) -> &SharedBindings {
        &self.bindings
    }

    /// Feed one key. `out` receives the commands to put (hint, messages).
    pub fn step(&mut self, key: KeyEvent, out: &mut Vec<Outgoing>) -> KeyStep {
        let was_pending = self.pending.is_pending();
        let class = self.class;
        let pending = &mut self.pending;
        let fed = self.bindings.read(|reg| match reg.class(class) {
            Ok(entry) => Some(pending.feed(key, entry.table())),
            Err(e) => {
                log::error!("{e}");
                None
            }
        });
        let Some(Some(feed)) = fed else {
            return KeyStep::Ignored;
        };
        match feed {
            Feed::Pending => {
                out.push(hint(self.pending_hint()));
                KeyStep::Consumed
            }
            Feed::Run(target) => {
                clear_hint(was_pending, out);
                KeyStep::Run(target)
            }
            Feed::Unbound(seq) => unbound(seq, was_pending, out),
        }
    }

    /// "C-w: s split-h  v split-v ..." for the keys typed so far.
    fn pending_hint(&self) -> String {
        let keys = self.pending.keys().to_vec();
        let prefix = KeySeq::from_keys(&keys).to_string();
        let next = self
            .bindings
            .read(|reg| continuation_text(reg, self.class, &keys))
            .unwrap_or_default();
        format!("{prefix}: {next}")
    }
}

fn continuation_text(reg: &super::BindingRegistry, class: &str, keys: &[KeyEvent]) -> String {
    let Ok(entry) = reg.class(class) else {
        return String::new();
    };
    let parts: Vec<String> = entry
        .table()
        .continuations(keys)
        .iter()
        .filter_map(|(seq, target)| {
            let next = seq.keys().get(keys.len())?;
            Some(format!("~{}~ {}", format_key(next), short_name(target)))
        })
        .collect();
    parts.join("  ")
}

fn short_name(target: &BindTarget) -> String {
    match target {
        BindTarget::Action { name, .. } => name.clone(),
        other => other.to_string(),
    }
}

fn hint(text: String) -> Outgoing {
    (CM_KEY_HINT, Some(Box::new(Some(text))))
}

fn clear_hint(was_pending: bool, out: &mut Vec<Outgoing>) {
    if was_pending {
        out.push((CM_KEY_HINT, Some(Box::new(None::<String>))));
    }
}

fn unbound(seq: KeySeq, was_pending: bool, out: &mut Vec<Outgoing>) -> KeyStep {
    if !was_pending {
        return KeyStep::Ignored;
    }
    clear_hint(was_pending, out);
    // Esc cancels a sequence quietly; any other unbound key is reported.
    let cancelled = seq.keys().last().is_some_and(|k| k.code() == KeyCode::Esc);
    if !cancelled {
        let msg = Message::warn("keys", format!("{seq} is not bound"));
        out.push((CM_STATUS_MESSAGE, Some(Box::new(msg))));
    }
    KeyStep::Consumed
}
