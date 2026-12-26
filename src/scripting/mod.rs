//! Tcl scripting engine — embeds rusticle interpreter with kairn bridge commands.

mod bridge_build;
mod bridge_editor;
mod bridge_git;
mod bridge_hook;
mod bridge_keymap;
mod bridge_keymap_opts;
mod bridge_lsp;
mod bridge_mcp_perm;
mod bridge_scan;
mod bridge_split;
mod bridge_statusbar;
mod bridge_statusbar_paging;
mod bridge_system;
mod bridge_todo;
mod bridge_view;
mod commands;
pub mod eval_limits;
pub mod hook_registry;
pub mod hooks;
mod load_report;
mod plugin_entry;
pub mod plugins;

pub use self::commands::{ScriptCommand, StateSnapshot};

use std::env;
use std::fs;
use std::mem;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use rusticle::error::TclError;
use rusticle::interpreter::Interpreter;
use rusticle::value::TclValue;

use self::eval_limits::EvalLimits;
use crate::commands::ViewContext;
use crate::lsp::config_commands::register_lsp_commands;
use crate::mcp::permissions::PermissionHandle;
use crate::scan::layer::Layer;
use crate::scan::state::{ScanHandle, ScanState};

use self::hooks::HookRegistry;

/// The scripting engine: interpreter + command queue + state snapshot.
pub struct ScriptEngine {
    interp: Interpreter,
    commands: Arc<Mutex<Vec<ScriptCommand>>>,
    snapshot: Arc<Mutex<StateSnapshot>>,
    pub(crate) hook_registry: Arc<Mutex<HookRegistry>>,
    scan: ScanHandle,
}

impl ScriptEngine {
    pub fn new(permissions: Option<PermissionHandle>) -> Self {
        let commands: Arc<Mutex<Vec<ScriptCommand>>> = Arc::new(Mutex::new(Vec::new()));
        let snapshot: Arc<Mutex<StateSnapshot>> = Arc::new(Mutex::new(StateSnapshot::default()));
        let hook_registry: Arc<Mutex<HookRegistry>> = Arc::new(Mutex::new(HookRegistry::new()));

        let scan = ScanState::shared(&env::var("HOME").unwrap_or_default());
        let mut interp = Interpreter::new();
        bridge_scan::register(&mut interp, scan.clone(), snapshot.clone());
        bridge_editor::register(&mut interp, commands.clone(), snapshot.clone());
        bridge_view::register(&mut interp, commands.clone());
        bridge_system::register(&mut interp, snapshot.clone(), commands.clone());
        bridge_build::register(&mut interp, commands.clone());
        bridge_build::register_grep(&mut interp, commands.clone());
        bridge_hook::register(&mut interp, hook_registry.clone());
        bridge_lsp::register(&mut interp, commands.clone());
        bridge_git::register(&mut interp, commands.clone());
        bridge_todo::register(&mut interp, commands.clone());
        bridge_split::register(&mut interp, commands.clone(), snapshot.clone());
        register_lsp_commands(&mut interp);
        if let Some(perms) = permissions {
            bridge_mcp_perm::register(&mut interp, perms);
        }

        // Default window title (user config can override)
        interp
            .eval("set window.title-expr {kairn:[system user]@[system hostname 1]:[system short-pwd 20][system busy]}")
            .ok();

        Self {
            interp,
            commands,
            snapshot,
            hook_registry,
            scan,
        }
    }

    /// The scan limits set by `scan` commands (shared with the app).
    pub fn scan(&self) -> &ScanHandle {
        &self.scan
    }

    /// Makes `scan set|add|del|reset` edit `layer` from now on.
    fn set_scan_layer(&self, layer: Layer) {
        match self.scan.lock() {
            Ok(mut state) => state.set_layer(layer),
            Err(e) => log::error!("scan config unavailable: {e}"),
        }
    }

    /// Register `keymap` on the application's live key bindings.
    pub fn set_bindings(&mut self, bindings: crate::keymap::SharedBindings) {
        bridge_keymap::register(&mut self.interp, bindings.clone());
        bridge_statusbar::register(&mut self.interp, bindings);
    }

    /// Register the MCP permission table (called after AppState is created).
    pub fn set_permissions(&mut self, perms: PermissionHandle) {
        bridge_mcp_perm::register(&mut self.interp, perms);
    }

    /// Evaluate a Tcl script. Returns the result or error message.
    pub fn eval(&mut self, script: &str) -> Result<String, String> {
        self.interp
            .eval(script)
            .map(|v| v.as_str().into_owned())
            .map_err(|e| e.message)
    }

    /// Evaluate a script someone else wrote (an agent, over MCP) within
    /// `limits`: past them it fails with "command limit exceeded" or "time
    /// limit exceeded". The limits end with the script, so configs, hooks and
    /// the user's own commands stay unlimited.
    pub fn eval_limited(&mut self, script: &str, limits: EvalLimits) -> Result<String, String> {
        self.interp.set_command_limit(Some(limits.commands()));
        self.interp.set_deadline(Some(Instant::now() + limits.time()));
        let result = self.eval(script);
        self.interp.set_command_limit(None);
        self.interp.set_deadline(None);
        result
    }

    /// Perform Tcl substitution (variable + command) without executing as a command.
    pub fn subst(&mut self, input: &str) -> Result<String, String> {
        // Wrap in double quotes so Tcl performs substitution and returns the string
        let script = format!("return \"{}\"", input.replace('\\', "\\\\").replace('"', "\\\""));
        self.interp
            .eval(&script)
            .map(|v| v.as_str().into_owned())
            .map_err(|e| e.message)
    }

    /// Check if a Tcl command or proc is registered.
    pub fn has_command(&self, name: &str) -> bool {
        self.interp.has_command(name) || self.interp.proc_names().contains(&name.to_string())
    }

    /// Get all registered Tcl command names (for completion).
    pub fn command_names(&self) -> Vec<String> {
        self.interp.command_names()
    }

    /// Get all user-defined proc names.
    pub fn proc_names(&self) -> Vec<String> {
        self.interp.proc_names()
    }

    /// Remove a user-defined proc by name.
    pub fn remove_proc(&mut self, name: &str) {
        self.interp.remove_proc(name);
    }

    /// Validate Tcl syntax without executing. Returns Ok(()) or error message.
    pub fn validate(&self, script: &str) -> Result<(), String> {
        let result = self.interp.validate(script);
        if result.is_ok() {
            Ok(())
        } else {
            let msg = result
                .errors
                .iter()
                .map(|e| e.message.as_str())
                .collect::<Vec<_>>()
                .join("; ");
            Err(msg)
        }
    }

    /// Load and evaluate a Tcl file (stops at the first error).
    pub fn load_file(&mut self, path: &Path) -> Result<(), String> {
        let content = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        self.eval(&content)?;
        Ok(())
    }

    /// Evaluate a config file command by command: every failing command is
    /// reported ("path:line: message") and the others still run.
    pub fn load_file_reporting(&mut self, path: &Path) -> Vec<String> {
        match fs::read_to_string(path) {
            Ok(content) => load_report::eval_reporting(&mut self.interp, path, &content),
            Err(e) => vec![format!("{}: {e}", path.display())],
        }
    }

    /// Access the underlying interpreter (for config variable reads).
    pub fn interpreter(&self) -> &Interpreter {
        &self.interp
    }

    /// The interpreter, to register config-only commands (`lsp-server`).
    pub fn interpreter_mut(&mut self) -> &mut Interpreter {
        &mut self.interp
    }

    /// Drain pending commands produced by scripts.
    pub fn drain_commands(&self) -> Vec<ScriptCommand> {
        if let Ok(mut cmds) = self.commands.lock() {
            mem::take(&mut *cmds)
        } else {
            Vec::new()
        }
    }

    pub fn hook_registry(&self) -> &Arc<Mutex<HookRegistry>> {
        &self.hook_registry
    }

    /// Update the state snapshot (called each tick from handler).
    pub fn update_snapshot(
        &self,
        ctx: &ViewContext,
        root_dir: &str,
        selection_text: &str,
        current_line_text: &str,
        split_direction: &str,
        split_linked: bool,
    ) {
        if let Ok(mut snap) = self.snapshot.lock() {
            snap.context = ctx.clone();
            snap.root_dir = root_dir.to_string();
            snap.selection_text = selection_text.to_string();
            snap.current_line_text = current_line_text.to_string();
            snap.split_direction = split_direction.to_string();
            snap.split_linked = split_linked;
        }
    }

    pub fn set_busy_count(&self, count: usize) {
        if let Ok(mut snap) = self.snapshot.lock() {
            snap.busy_count = count;
        }
    }

    pub fn set_clipboard(&self, handle: txv_core::clipboard_ring::ClipboardHandle) {
        if let Ok(mut snap) = self.snapshot.lock() {
            snap.clipboard = Some(handle);
        }
    }

    pub fn set_roots(&self, roots: &[&str]) {
        if let Ok(mut snap) = self.snapshot.lock() {
            snap.roots = roots.iter().map(|s| s.to_string()).collect();
        }
    }

    /// Get captured output from puts commands.
    pub fn get_output(&self) -> Vec<String> {
        self.interp.get_output().to_vec()
    }

    /// Clear captured output.
    pub fn clear_output(&mut self) {
        self.interp.clear_output();
    }

    /// Load config files in standard order. Errors are collected, never fatal.
    /// Plugins are handled separately by PluginManager.
    pub fn load_config(&mut self, root_dir: &Path) -> Vec<String> {
        let mut warnings = Vec::new();
        self.set_scan_layer(Layer::User);
        let home = env::var("HOME").unwrap_or_default();
        if !home.is_empty() {
            let config = Path::new(&home).join(".kairn/config.tcl");
            if config.exists() {
                warnings.extend(self.load_file_reporting(&config));
            }
        }
        let project_init = root_dir.join(".kairn/init.tcl");
        if project_init.exists() {
            self.set_scan_layer(Layer::Project);
            warnings.extend(self.load_file_reporting(&project_init));
            self.set_scan_layer(Layer::User);
        }
        warnings
    }
}

impl Default for ScriptEngine {
    fn default() -> Self {
        Self::new(None)
    }
}

pub(crate) fn arg_str(args: &[TclValue], idx: usize) -> Result<String, TclError> {
    args.get(idx)
        .map(|v| v.as_str().into_owned())
        .ok_or_else(|| TclError::new(format!("missing argument {idx}")))
}

pub(crate) fn arg_opt(args: &[TclValue], idx: usize) -> Option<String> {
    args.get(idx).map(|v| v.as_str().into_owned())
}
