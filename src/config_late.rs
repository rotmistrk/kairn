//! Settings from every config file. `~/.config/kairn/init.tcl` is read
//! first (it sets up the app state); `~/.kairn/config.tcl`, the project's
//! `.kairn/init.tcl` and the plugins run after it in the same interpreter,
//! so the settings are read once more when they have run, and what they
//! changed is applied before the workspace is built.

use txv_core::clipboard_ring::new_clipboard;
use txv_core::message::Message;

use crate::app_state::AppState;
use crate::config::extract_settings;
use crate::keymap::apply_key_setting;
use crate::lsp::config_commands::apply_lsp_config;

/// Re-read the settings after all config files ran; apply what they
/// changed. Errors (a bad `keys.*` value) go to the messages.
pub(crate) fn apply_late_settings(state: &mut AppState) {
    let fresh = extract_settings(state.script().interpreter());
    let earlier = state.settings().key_settings().to_vec();
    let late_keys: Vec<(String, String)> = fresh
        .key_settings()
        .iter()
        .filter(|kv| !earlier.contains(kv))
        .cloned()
        .collect();
    if fresh.clipboard_max() != state.settings().clipboard_max() {
        let clip = new_clipboard(fresh.clipboard_max());
        state.script_mut().set_clipboard(clip.clone());
        *state.editor_mut().clipboard_mut() = clip;
    }
    state.lsp_sub_mut().pending_mut().set_timeout_secs(fresh.lsp_timeout);
    *state.settings_mut() = fresh;
    apply_lsp_config(state.scripting.script().interpreter(), state.lsp.registry_mut());
    for (var, value) in late_keys {
        let applied = state.bindings().write(|reg| apply_key_setting(reg, &var, &value));
        if let Err(e) = applied.and_then(|r| r) {
            report(state, e);
        }
    }
}

fn report(state: &mut AppState, error: String) {
    log::warn!("{error}");
    if let Ok(mut ring) = state.messages.lock() {
        ring.push(Message::error("config", error));
    }
    state.ui_mut().set_show_messages_on_start(true);
}
