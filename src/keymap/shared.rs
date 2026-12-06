//! `SharedBindings` — one registry, read by views and changed by `keymap`.

use std::sync::{Arc, RwLock};

use super::default_status::default_status_layout;
use super::defaults::default_registry;
use super::key_context::KeyContext;
use super::registry::BindingRegistry;
use super::status_layout::StatusLayout;

/// A handle to the application's binding registry, the dispatcher's state
/// and what the status bar shows of them. Clones share all three.
#[derive(Clone, Debug)]
pub struct SharedBindings {
    inner: Arc<RwLock<BindingRegistry>>,
    context: Arc<RwLock<KeyContext>>,
    layout: Arc<RwLock<StatusLayout>>,
}

impl SharedBindings {
    pub fn new(registry: BindingRegistry) -> Self {
        Self {
            inner: Arc::new(RwLock::new(registry)),
            context: Arc::new(RwLock::new(KeyContext::default())),
            layout: Arc::new(RwLock::new(default_status_layout())),
        }
    }

    /// Read the dispatcher's state (None: lock poisoned, logged).
    pub fn context<R>(&self, f: impl FnOnce(&KeyContext) -> R) -> Option<R> {
        match self.context.read() {
            Ok(guard) => Some(f(&guard)),
            Err(e) => {
                log::error!("key context lock poisoned: {e}");
                None
            }
        }
    }

    /// Change the dispatcher's state (a poisoned lock is logged).
    pub fn context_mut(&self, f: impl FnOnce(&mut KeyContext)) {
        match self.context.write() {
            Ok(mut guard) => f(&mut guard),
            Err(e) => log::error!("key context lock poisoned: {e}"),
        }
    }

    /// Read the status bar layout (None: lock poisoned, logged).
    pub fn layout<R>(&self, f: impl FnOnce(&StatusLayout) -> R) -> Option<R> {
        match self.layout.read() {
            Ok(guard) => Some(f(&guard)),
            Err(e) => {
                log::error!("status layout lock poisoned: {e}");
                None
            }
        }
    }

    /// Change the status bar layout. A poisoned lock is an error.
    pub fn layout_mut<R>(&self, f: impl FnOnce(&mut StatusLayout) -> R) -> Result<R, String> {
        match self.layout.write() {
            Ok(mut guard) => Ok(f(&mut guard)),
            Err(e) => Err(format!("status layout lock poisoned: {e}")),
        }
    }

    /// Read the registry. A poisoned lock is logged and gives `None`.
    pub fn read<R>(&self, f: impl FnOnce(&BindingRegistry) -> R) -> Option<R> {
        match self.inner.read() {
            Ok(guard) => Some(f(&guard)),
            Err(e) => {
                log::error!("key bindings lock poisoned: {e}");
                None
            }
        }
    }

    /// Change the registry. A poisoned lock is an error.
    pub fn write<R>(&self, f: impl FnOnce(&mut BindingRegistry) -> R) -> Result<R, String> {
        match self.inner.write() {
            Ok(mut guard) => Ok(f(&mut guard)),
            Err(e) => Err(format!("key bindings lock poisoned: {e}")),
        }
    }
}

/// A new registry with the default bindings. A bad default is a bug (a
/// test keeps them valid), logged here.
pub fn default_bindings() -> SharedBindings {
    let (registry, errors) = default_registry();
    for e in errors {
        log::error!("default key binding: {e}");
    }
    SharedBindings::new(registry)
}
