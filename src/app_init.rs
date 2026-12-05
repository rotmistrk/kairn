//! App initialization — shared between main() and test harness.

use std::path::Path;
use std::sync::Once;

use txv_core::program::Program;
use txv_widgets::sidekick_manager::SidekickManager;
use txv_widgets::tiled_workspace;

use crate::build_desktop::{build_workspace, build_workspace_for};
use crate::commands::register_commands;
use crate::completer::AppCompleter;
use crate::handler::AppState;
use crate::loaded_config::LoadedConfig;
use crate::open_files::file_key;
use crate::settings::GitKeys;
use crate::startup::configure_app_state;
use crate::status::build_status_bar;
use crate::views::tree::FileTreeView;

/// Ensure command metadata is registered once (for help system).
static REGISTER_COMMANDS: Once = Once::new();

/// Register the command names (once per process): they are the actions of
/// the `global` key bindings, so configs need them before they load.
pub fn ensure_commands_registered() {
    REGISTER_COMMANDS.call_once(|| {
        tiled_workspace::register_commands();
        register_commands();
    });
}

/// Build the full application: AppState + Program, ready to run.
/// This is the single source of truth for app initialization.
pub fn build_app(root_dir: &Path) -> (Program, AppState) {
    ensure_commands_registered();
    build_app_with_config(root_dir, LoadedConfig::user())
}

/// `build_app` with a given config (tests load their own `init.tcl`).
pub fn build_app_with_config(root_dir: &Path, config: LoadedConfig) -> (Program, AppState) {
    ensure_commands_registered();
    // Same root as main() (which canonicalizes the CLI path), so tests and the
    // app see identical paths: editors hold canonical paths (open_files.rs).
    let canonical_root = file_key(root_dir);
    let root_dir = canonical_root.as_path();

    let mut app_state = AppState::from_config(root_dir.to_path_buf(), config);
    configure_app_state(&mut app_state, root_dir);

    let mut desktop = build_workspace_for(root_dir, app_state.settings(), app_state.bindings());
    desktop.set_wide_threshold(app_state.settings().layout_wide_threshold());
    desktop.set_focus_subpanels(true);
    apply_tree_icons(&mut desktop, &app_state);
    apply_tree_connectors(&mut desktop, &app_state);
    apply_todo_clipboard(&mut desktop, &app_state);
    let mut completer = AppCompleter::new(root_dir.to_path_buf(), app_state.scripting().command_list().clone());
    completer.set_lsp_languages(app_state.lsp_languages().clone());
    completer.set_roots(app_state.scripting().completer_roots().clone());
    let status = build_status_bar(
        Box::new(completer),
        app_state.settings().clock_interval(),
        root_dir.to_path_buf(),
        app_state.bindings(),
        app_state.editor().clipboard().clone(),
        app_state.editor().command_history().clone(),
    );
    let mut program = Program::new(Box::new(status), Box::new(desktop));
    program.insert_named("sidekick", Box::new(SidekickManager::new()));

    (program, app_state)
}

/// Build with custom git keys (for when config is already loaded externally).
pub fn build_app_with(root_dir: &Path, git_keys: GitKeys, app_state: &mut AppState) -> Program {
    let mut desktop = build_workspace(root_dir, git_keys, app_state.bindings());
    desktop.set_wide_threshold(app_state.settings().layout_wide_threshold());
    desktop.set_focus_subpanels(true);
    apply_tree_icons(&mut desktop, app_state);
    apply_tree_connectors(&mut desktop, app_state);

    let mut completer = AppCompleter::new(root_dir.to_path_buf(), app_state.scripting().command_list().clone());
    completer.set_lsp_languages(app_state.lsp_languages().clone());
    completer.set_roots(app_state.scripting().completer_roots().clone());
    let status = build_status_bar(
        Box::new(completer),
        app_state.settings().clock_interval(),
        root_dir.to_path_buf(),
        app_state.bindings(),
        app_state.editor().clipboard().clone(),
        app_state.editor().command_history().clone(),
    );
    let mut program = Program::new(Box::new(status), Box::new(desktop));
    program.insert_named("sidekick", Box::new(SidekickManager::new()));
    program
}

fn apply_tree_icons(desktop: &mut txv_widgets::tiled_workspace::TiledWorkspace, state: &AppState) {
    if !state.settings().tree_icons() {
        return;
    }
    let Some(panel) = desktop.panel_mut(0) else {
        return;
    };
    let Some(view) = panel.view_at_mut(0) else {
        return;
    };
    if let Some(tree) = view.as_any_mut().and_then(|a| a.downcast_mut::<FileTreeView>()) {
        tree.set_show_icons(true);
    }
}

fn apply_tree_connectors(desktop: &mut txv_widgets::tiled_workspace::TiledWorkspace, state: &AppState) {
    if !state.settings().tree_connectors() {
        return;
    }
    let Some(panel) = desktop.panel_mut(0) else {
        return;
    };
    let Some(view) = panel.view_at_mut(0) else {
        return;
    };
    if let Some(tree) = view.as_any_mut().and_then(|a| a.downcast_mut::<FileTreeView>()) {
        tree.inner.set_show_connectors(true);
    }
}

fn apply_todo_clipboard(desktop: &mut txv_widgets::tiled_workspace::TiledWorkspace, state: &AppState) {
    use crate::views::todo_tree::TodoTreeView;
    let Some(panel) = desktop.panel_mut(0) else {
        return;
    };
    for i in 0..panel.tab_count() {
        let Some(view) = panel.view_at_mut(i) else {
            continue;
        };
        if let Some(todo) = view.as_any_mut().and_then(|a| a.downcast_mut::<TodoTreeView>()) {
            todo.clipboard = Some(state.editor().clipboard().clone());
        }
    }
}
