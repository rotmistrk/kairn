//! TerminalView — real PTY terminal backed by txv-widgets::PtyTerminal.

use std::env;
use std::path::Path;

use txv_core::cell::Style;
use txv_core::event::Event;
use txv_core::palette::{palette, StyleId};
use txv_core::prelude::ViewState;
use txv_core::view::{HandleResult, View};

pub use txv_widgets::PtyTerminal as TerminalView;

use crate::agent_kind::AgentKind;
use crate::keymap::SharedBindings;
use crate::settings::AppSettings;
use crate::term_settings::TermSettings;

/// Create a shell terminal with the default settings.
/// A shell with the default settings; `bindings`: its scroll-mode keys.
pub fn new_shell_terminal(bindings: &SharedBindings) -> Box<dyn View> {
    new_shell_terminal_with_config(&TermSettings::shell(&AppSettings::default(), bindings))
}

/// Create a shell terminal with these settings.
pub fn new_shell_terminal_with_config(settings: &TermSettings) -> Box<dyn View> {
    // In test environments, don't spawn a real PTY
    if env::var("KAIRN_TEST").is_ok() {
        return Box::new(FallbackTerminal::new("Shell"));
    }
    match TerminalView::spawn_shell_with_scrollback(80, 24, settings.scrollback()) {
        Ok(mut term) => {
            settings.apply(&mut term);
            Box::new(term)
        }
        Err(e) => {
            log::error!("Failed to spawn shell: {}", e);
            Box::new(FallbackTerminal::with_error("Shell (failed)", format!("{e}")))
        }
    }
}

/// Create a shell terminal that runs a specific command.
pub fn new_shell_with_command(cmd: &str, cwd: &Path, settings: &TermSettings) -> Box<dyn View> {
    if env::var("KAIRN_TEST").is_ok() {
        return Box::new(FallbackTerminal::new("Run"));
    }
    match TerminalView::spawn_command("sh", &["-c", cmd], cwd, 80, 24) {
        Ok(mut term) => {
            settings.apply(&mut term);
            Box::new(term)
        }
        Err(e) => {
            log::error!("Failed to run command '{}': {}", cmd, e);
            Box::new(FallbackTerminal::with_error("Run (failed)", format!("{e}")))
        }
    }
}

/// Spawn a kiro terminal from a fully-built argv list.
/// First element is the program, rest are arguments.
/// KAIRN_MCP_SOCKET and KAIRN_TAB (the stable tab id) are injected into the environment.
pub fn new_kiro_terminal_argv(
    argv: &[String],
    cwd: &Path,
    settings: &TermSettings,
    tab_id: &str,
    kind: AgentKind,
) -> Box<dyn View> {
    let product = kind.product();
    if env::var("KAIRN_TEST").is_ok() {
        return Box::new(FallbackTerminal::new(product));
    }
    let (program, args) = match argv.split_first() {
        Some((p, a)) => (p.as_str(), a),
        None => {
            return Box::new(FallbackTerminal::with_error(
                format!("{product} (failed)"),
                format!("empty {} command", kind.source()),
            ));
        }
    };
    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let socket_val = env::var("KAIRN_MCP_SOCKET").unwrap_or_default();
    let envs = agent_env(&socket_val, tab_id);
    match TerminalView::spawn_command_with_env(program, &arg_refs, cwd, 80, 24, &envs) {
        Ok(mut term) => {
            settings.apply(&mut term);
            Box::new(term)
        }
        Err(e) => {
            log::error!("Failed to spawn {}: {}", kind.source(), e);
            Box::new(FallbackTerminal::with_error(
                format!("{product} (failed)"),
                format!("{program}: {e}"),
            ))
        }
    }
}

/// The variables an agent's hooks and MCP bridge need to find kairn again.
fn agent_env<'a>(socket: &'a str, tab_id: &'a str) -> Vec<(&'a str, &'a str)> {
    let mut envs = Vec::new();
    if !socket.is_empty() {
        envs.push(("KAIRN_MCP_SOCKET", socket));
    }
    if !tab_id.is_empty() {
        envs.push(("KAIRN_TAB", tab_id));
    }
    envs
}

/// Minimal fallback when PTY spawn fails.
struct FallbackTerminal {
    state: ViewState,
    title: String,
    message: String,
}

impl FallbackTerminal {
    fn new(title: impl Into<String>) -> Self {
        Self {
            state: ViewState::default(),
            title: title.into(),
            message: String::new(),
        }
    }

    fn with_error(title: impl Into<String>, error: impl Into<String>) -> Self {
        Self {
            state: ViewState::default(),
            title: title.into(),
            message: error.into(),
        }
    }
}

impl View for FallbackTerminal {
    txv_core::delegate_view_state!(state, override { title });

    fn title(&self) -> &str {
        &self.title
    }

    fn draw(&mut self) {
        let style = Style::default();
        let err_style = palette().style(StyleId::StateError);
        self.state.buffer_mut().print(0, 0, &format!("[{}]", self.title), style);
        if !self.message.is_empty() {
            self.state.buffer_mut().print(0, 1, &self.message, err_style);
            self.state
                .buffer_mut()
                .print(0, 2, "Check that the command is installed and in PATH.", style);
        }
    }

    fn handle(&mut self, _event: &Event) -> HandleResult {
        HandleResult::Ignored
    }
}
