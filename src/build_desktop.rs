//! Workspace builder — constructs the initial kairn layout.

use std::path::Path;
use std::sync::Arc;

use txv_core::view::View;
use txv_widgets::tiled_workspace::keymap::WorkspaceKeymap;
use txv_widgets::tiled_workspace::types::{PanelConfig, PanelPosition, SplitNode};
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::git_watcher::{GitWatcher, WatchHandle};
use crate::keymap::SharedBindings;
use crate::settings::AppSettings;
use crate::slots::{insert_tab, SlotId, PANEL_COUNT};
use crate::term_settings::TermSettings;
use crate::views::git_changes::GitChangesView;
use crate::views::problems::ProblemsView;
use crate::views::terminal::{new_shell_terminal, new_shell_terminal_with_config};
use crate::views::todo_tree::TodoTreeView;
use crate::views::tree::FileTreeView;
use crate::views::welcome::WelcomeView;
use txv_widgets::TabLabel;

pub fn create_workspace_shell() -> TiledWorkspace {
    let configs = vec![
        PanelConfig::fixed("Files", PanelPosition::Left),
        PanelConfig::new("Editor", PanelPosition::Center).with_splittable(),
        PanelConfig::new("Tools", PanelPosition::Right).with_splittable(),
    ];
    let wide_layout = SplitNode::h(vec![
        (0.2, SplitNode::leaf(0)),
        (0.4, SplitNode::leaf(1)),
        (0.4, SplitNode::leaf(2)),
    ]);
    let narrow_layout = SplitNode::v(vec![
        (
            0.7,
            SplitNode::h(vec![(0.2, SplitNode::leaf(0)), (0.8, SplitNode::leaf(1))]),
        ),
        (0.3, SplitNode::leaf(2)),
    ]);
    let mut ws = TiledWorkspace::new(configs, wide_layout, narrow_layout, 300);
    ws.set_narrow_threshold(200);
    ws.set_handle_keys(false);
    ws.set_v_divider_gaps(false);

    configure_keymap(&mut ws);
    for i in 0..PANEL_COUNT {
        if let Some(panel) = ws.panel_mut(i) {
            panel.bar_mut().set_handle_keys(false);
        }
    }
    ws.focus_panel(0);
    ws
}

/// The workspace handles no keys itself: class `global` binds them to its
/// commands, so every workspace key can be rebound or unbound.
fn configure_keymap(ws: &mut TiledWorkspace) {
    ws.set_keymap(WorkspaceKeymap::unbound());
}

/// Build the standard kairn workspace with tree, welcome, and terminal.
/// The shell uses default terminal settings; use [`build_workspace_for`] at startup.
/// `bindings`: the application's key bindings (the tree reads them).
pub fn build_workspace(root_dir: &Path, bindings: &SharedBindings) -> TiledWorkspace {
    build_workspace_with_terminal(root_dir, new_shell_terminal(bindings), bindings)
}

/// Build the workspace with the initial shell configured from `settings`
/// (`terminal.cursor-area`, scrollback size).
pub fn build_workspace_for(root_dir: &Path, settings: &AppSettings, bindings: &SharedBindings) -> TiledWorkspace {
    let term = new_shell_terminal_with_config(&TermSettings::shell(settings, bindings));
    build_workspace_with_terminal(root_dir, term, bindings)
}

fn build_workspace_with_terminal(root_dir: &Path, term: Box<dyn View>, bindings: &SharedBindings) -> TiledWorkspace {
    let mut ws = create_workspace_shell();

    let watcher = GitWatcher::new(root_dir).map(Arc::new);
    let tree_handle = watcher.as_ref().map(|w| WatchHandle::new(w.clone()));
    let git_handle = watcher.as_ref().map(|w| WatchHandle::new(w.clone()));

    let tree = FileTreeView::new(root_dir.to_path_buf(), tree_handle, bindings.clone());
    insert_tab(&mut ws, SlotId::Left, TabLabel::new("Files"), Box::new(tree));

    let git_panel = GitChangesView::new(root_dir.to_path_buf(), git_handle, bindings.clone());
    insert_tab(&mut ws, SlotId::Left, TabLabel::new("Git"), Box::new(git_panel));

    let todo_panel = TodoTreeView::new(root_dir, bindings.clone());
    insert_tab(&mut ws, SlotId::Left, TabLabel::new("Todo"), Box::new(todo_panel));

    if let Some(panel) = ws.panel_mut(SlotId::Left as usize) {
        panel.set_active(0);
    }

    let welcome = WelcomeView::new(root_dir.to_path_buf(), bindings.clone());
    insert_tab(&mut ws, SlotId::Center, TabLabel::new("Welcome"), Box::new(welcome));

    insert_tab(&mut ws, SlotId::Tools, TabLabel::named("Shell", "0"), term);

    let problems = ProblemsView::new(root_dir, bindings.clone());
    insert_tab(&mut ws, SlotId::Tools, TabLabel::new("Problems"), Box::new(problems));

    if let Some(panel) = ws.panel_mut(SlotId::Tools as usize) {
        panel.set_active(0);
    }

    ws
}
