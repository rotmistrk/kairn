//! `ClassKeys` — a view's link to the live bindings of its class.

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{normalize, Feed, KeyPending, KeySeq, Lookup};
use txv_core::message::Message;
use txv_core::prelude::{KeyCode, KeyEvent};
use txv_widgets::CM_STATUS_MESSAGE;

use super::key_step::KeyStep;
use super::shared::SharedBindings;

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

    /// True while a sequence is half typed here.
    pub fn is_pending(&self) -> bool {
        self.pending.is_pending()
    }

    /// The view got the focus: its class is the active view class.
    pub fn focused(&self) {
        let class = self.class;
        self.bindings.context_mut(|c| c.set_view_classes(&[class]));
    }

    /// The view lost the focus: its class is no longer active.
    pub fn unfocused(&mut self) {
        self.pending.cancel();
        let class = self.class;
        self.bindings.context_mut(|c| {
            c.set_pending(class, &[]);
            c.clear_view_classes(&[class]);
        });
    }

    /// Feed one key. `out` receives the commands to put (messages). The
    /// half-typed sequence goes to the key context (the status bar shows it).
    pub fn step(&mut self, key: KeyEvent, out: &mut Vec<Outgoing>) -> KeyStep {
        let was_pending = self.pending.is_pending();
        if was_pending && self.is_paging_key(key) {
            self.bindings.context_mut(|c| c.next_page());
            return KeyStep::Consumed;
        }
        let class = self.class;
        let pending = &mut self.pending;
        let fed = self.bindings.read(|reg| match reg.class(class) {
            Ok(entry) => Some(pending.feed(key, entry.table())),
            Err(e) => {
                log::error!("{e}");
                None
            }
        });
        let keys = self.pending.keys().to_vec();
        self.bindings.context_mut(|c| c.set_pending(class, &keys));
        let Some(Some(feed)) = fed else {
            return KeyStep::Ignored;
        };
        match feed {
            Feed::Pending => KeyStep::Consumed,
            Feed::Run(target) => KeyStep::Run(target),
            Feed::Unbound(seq) => unbound(seq, was_pending, out),
        }
    }

    /// The paging key (`statusbar paging -key`) while it is not itself a
    /// continuation of the keys typed so far.
    fn is_paging_key(&self, key: KeyEvent) -> bool {
        let paging = self.bindings.layout(|l| l.paging_key()).flatten();
        if paging.map(normalize) != Some(normalize(key)) {
            return false;
        }
        let mut keys = self.pending.keys().to_vec();
        keys.push(key);
        let class = self.class;
        let continues = self
            .bindings
            .read(|reg| {
                reg.class(class)
                    .map(|c| !matches!(c.table().lookup(&keys), Lookup::None))
            })
            .and_then(Result::ok)
            .unwrap_or(false);
        !continues
    }
}

fn unbound(seq: KeySeq, was_pending: bool, out: &mut Vec<Outgoing>) -> KeyStep {
    if !was_pending {
        return KeyStep::Ignored;
    }
    // Esc cancels a sequence quietly; any other unbound key is reported.
    let cancelled = seq.keys().last().is_some_and(|k| k.code() == KeyCode::Esc);
    if !cancelled {
        let msg = Message::warn("keys", format!("{seq} is not bound"));
        out.push((CM_STATUS_MESSAGE, Some(Box::new(msg))));
    }
    KeyStep::Consumed
}
