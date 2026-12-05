//! The user config as loaded at startup, ready to build the app state.

use std::path::Path;

use crate::app_init::ensure_commands_registered;
use crate::config::{load_config_into, load_user_config};
use crate::keymap::{default_bindings, SharedBindings};
use crate::scripting::ScriptEngine;
use crate::settings::AppSettings;

/// Settings, the interpreter that evaluated the config (with its procs,
/// hooks and `keymap` changes), the bindings, and the config's errors.
pub struct LoadedConfig {
    pub(crate) settings: AppSettings,
    pub(crate) engine: ScriptEngine,
    pub(crate) bindings: SharedBindings,
    pub(crate) errors: Vec<String>,
}

impl LoadedConfig {
    /// The user's `init.tcl` (XDG config dir).
    pub fn user() -> Self {
        Self::load(load_user_config)
    }

    /// A given config file (tests, `--config`).
    pub fn from_file(path: &Path) -> Self {
        Self::load(|engine| load_config_into(engine, path))
    }

    fn load(read: impl FnOnce(&mut ScriptEngine) -> (AppSettings, Vec<String>)) -> Self {
        ensure_commands_registered();
        let bindings = default_bindings();
        let mut engine = ScriptEngine::new(None);
        engine.set_bindings(bindings.clone());
        let (settings, errors) = read(&mut engine);
        Self {
            settings,
            engine,
            bindings,
            errors,
        }
    }
}
