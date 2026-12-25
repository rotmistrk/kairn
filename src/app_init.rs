//! App initialization — shared between main() and test harness.

use std::path::Path;
use std::sync::Once;

use txv_core::message::Message;
use txv_core::program::Program;
use txv_widgets::sidekick_manager::SidekickManager;
use txv_widgets::tiled_workspace;

use crate::build_desktop::build_workspace_for;
use crate::commands::register_commands;
use crate::completer::AppCompleter;
use crate::handler::AppState;
use crate::handler_iterm::start_iterm;
use crate::loaded_config::LoadedConfig;
use crate::open_files::file_key;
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
    start_iterm(&mut app_state);

    let mut desktop = build_workspace_for(root_dir, app_state.settings(), app_state.bindings());
    desktop.set_wide_threshold(app_state.settings().layout_wide_threshold());
    desktop.set_focus_subpanels(true);
    apply_tree_icons(&mut desktop, &app_state);
    apply_tree_connectors(&mut desktop, &app_state);
    apply_todo_clipboard(&mut desktop, &app_state);
    apply_scan_limits(&mut desktop, &app_state);
    let mut completer = AppCompleter::new(root_dir.to_path_buf(), app_state.scripting().command_list().clone());
    completer.set_lsp_languages(app_state.lsp_languages().clone());
    completer.set_roots(app_state.scripting().completer_roots().clone());
    completer.set_kiro_names(app_state.kiro_registry().named_tabs());
    completer.set_claude_names(app_state.claude_registry().named_tabs());
    // Restored tabs are checked against it and `kiro --resume-id=` completes from it.
    let kiro_cmd = app_state.settings().kiro().cmd().to_vec();
    app_state.kiro_restore().list().refresh(&kiro_cmd, root_dir);
    completer.set_kiro_sessions(app_state.kiro_restore().list().clone());
    let status = build_status_bar(
        Box::new(completer),
        app_state.settings().clock_interval(),
        root_dir.to_path_buf(),
        app_state.scripting().scan_limits(),
        app_state.bindings(),
        app_state.editor().clipboard().clone(),
        app_state.editor().command_history().clone(),
    );
    let mut program = Program::new(Box::new(status), Box::new(desktop));
    note_scan_limits(&program, &app_state, root_dir);
    program.insert_named("sidekick", Box::new(SidekickManager::new()));

    (program, app_state)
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

/// The file tree and the Git panel scan within the config's scan limits.
fn apply_scan_limits(desktop: &mut txv_widgets::tiled_workspace::TiledWorkspace, state: &AppState) {
    use crate::views::git_changes::GitChangesView;
    let Some(panel) = desktop.panel_mut(0) else {
        return;
    };
    for i in 0..panel.tab_count() {
        let Some(any) = panel.view_at_mut(i).and_then(|v| v.as_any_mut()) else {
            continue;
        };
        if let Some(tree) = any.downcast_mut::<FileTreeView>() {
            tree.set_scan_limits(state.scripting().scan_limits());
        } else if let Some(git) = any.downcast_mut::<GitChangesView>() {
            git.set_scan_limits(state.scripting().scan_limits());
        }
    }
}

/// Say once, at startup, what the scan limits change for the root (`~`, `/`).
fn note_scan_limits(program: &Program, state: &AppState, root: &Path) {
    if let Some(note) = state.scripting().scan_limits().startup_note(root) {
        let msg = Message::info("scan", note);
        program
            .sink()
            .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
    }
}
