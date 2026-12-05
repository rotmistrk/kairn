//! `SharedBindings` — one registry, read by views and changed by `keymap`.

use std::sync::{Arc, RwLock};

use super::defaults::default_registry;
use super::registry::BindingRegistry;

/// A handle to the application's binding registry. Clones share it.
#[derive(Clone, Debug)]
pub struct SharedBindings {
    inner: Arc<RwLock<BindingRegistry>>,
}

impl SharedBindings {
    pub fn new(registry: BindingRegistry) -> Self {
        Self {
            inner: Arc::new(RwLock::new(registry)),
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
