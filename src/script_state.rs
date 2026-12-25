//! Scripting subsystem state: engine, hooks, plugins, completions.

use std::time::{Duration, Instant};

use crate::completer::{CommandList, RootsList};
use crate::scan::limits::ScanLimits;
use crate::scripting::hooks::HookTrigger;
use crate::scripting::plugins::PluginManager;
use crate::scripting::ScriptEngine;

use crate::interval::Interval;

/// How often plugin directories are rescanned for new or changed plugins.
const PLUGIN_RESCAN: Duration = Duration::from_secs(5);

/// Scripting subsystem state.
pub(crate) struct ScriptState {
    script: ScriptEngine,
    pending_hooks: Vec<HookTrigger>,
    plugins: PluginManager,
    command_list: CommandList,
    completer_roots: RootsList,
    plugin_rescan: Interval,
}

impl ScriptState {
    pub(crate) fn new(script: ScriptEngine, command_list: CommandList, completer_roots: RootsList) -> Self {
        Self {
            script,
            pending_hooks: Vec::new(),
            plugins: PluginManager::new(),
            command_list,
            completer_roots,
            plugin_rescan: Interval::new(PLUGIN_RESCAN),
        }
    }

    pub(crate) fn script(&self) -> &ScriptEngine {
        &self.script
    }

    /// The scan limits the `scan` command sets, for background scans.
    pub(crate) fn scan_limits(&self) -> ScanLimits {
        ScanLimits::new(self.script().scan().clone())
    }

    pub(crate) fn script_mut(&mut self) -> &mut ScriptEngine {
        &mut self.script
    }

    pub(crate) fn pending_hooks(&self) -> &[HookTrigger] {
        &self.pending_hooks
    }

    pub(crate) fn pending_hooks_mut(&mut self) -> &mut Vec<HookTrigger> {
        &mut self.pending_hooks
    }

    pub(crate) fn plugins_mut(&mut self) -> &mut PluginManager {
        &mut self.plugins
    }

    pub(crate) fn command_list(&self) -> &CommandList {
        &self.command_list
    }

    pub(crate) fn completer_roots(&self) -> &RootsList {
        &self.completer_roots
    }

    /// True when it is time to rescan the plugin directories.
    pub(crate) fn plugin_rescan_due(&mut self, now: Instant) -> bool {
        self.plugin_rescan.due(now)
    }

    /// Refresh plugins and return warnings.
    pub(crate) fn refresh_plugins(&mut self) -> Vec<String> {
        self.plugins.refresh(&mut self.script)
    }
}
