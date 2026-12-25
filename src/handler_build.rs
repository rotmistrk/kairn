//! Build/run/test command handlers — async execution with ResultsView output.

use txv_core::message::Message;
use txv_core::program::CommandContext;
use txv_core::run::Waker;
use txv_core::view::EventSink;
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::build;
use crate::desktop::{close_tab, SlotId};
use crate::handler::{downcast_desktop, AppState};
use crate::handler_evict::try_insert_tab;
use crate::open_files::active_file;
use crate::root_paths::RootPaths;
use crate::task_handle::TaskHandle;
use crate::task_progress::TaskKind;
use crate::term_settings::TermSettings;
use crate::views::editor::EditorView;
use crate::views::results::ResultsView;
use crate::views::terminal::new_shell_with_command;
use txv_widgets::TabLabel;

/// Handle :build — spawn async build, show results in right panel.
pub fn handle_build(ctx: &mut CommandContext, state: &mut AppState) {
    let cmd = tcl_override(state.scripting_mut().script_mut(), "build-command")
        .or_else(|| build::resolve_build_cmd(state.root_dir()));
    let Some(cmd) = cmd else {
        report_no_cmd(ctx, "build");
        return;
    };
    spawn_task(ctx, state, &cmd, "Build");
}

/// Handle :run — run project in a shell tab.
pub fn handle_run(ctx: &mut CommandContext, state: &mut AppState) {
    let sink = ctx.sink().clone();
    let cmd = tcl_override(state.scripting_mut().script_mut(), "run-command").or_else(|| {
        Some(
            state
                .settings()
                .run_command()
                .clone()
                .unwrap_or_else(|| detect_run_command(state.root_dir())),
        )
    });
    let Some(cmd) = cmd else {
        return;
    };
    if let Some(desktop) = downcast_desktop(ctx.desktop_mut()) {
        close_tab(desktop, SlotId::Tools, &TabLabel::new("Run"));
        let term = new_shell_with_command(
            &cmd,
            state.root_dir(),
            &TermSettings::run(state.settings(), state.bindings()),
        );
        try_insert_tab(desktop, state, &sink, SlotId::Tools, "Run".into(), term);
        desktop.focus_panel(SlotId::Tools as usize);
    }
}

/// Handle :test — spawn async test, show results.
pub fn handle_test(ctx: &mut CommandContext, state: &mut AppState) {
    let cmd = tcl_override(state.scripting_mut().script_mut(), "test-command")
        .or_else(|| build::resolve_test_cmd(state.root_dir()));
    let Some(cmd) = cmd else {
        report_no_cmd(ctx, "test");
        return;
    };
    spawn_task(ctx, state, &cmd, "Test");
}

/// Handle :test-file — test the file in the active tab.
pub fn handle_test_file(ctx: &mut CommandContext, state: &mut AppState) {
    let file = downcast_desktop(ctx.desktop_mut())
        .and_then(active_file)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();
    let Some(cmd) = build::resolve_test_file_cmd(state.root_dir(), &file) else {
        report_no_cmd(ctx, "test-file");
        return;
    };
    spawn_task(ctx, state, &cmd, "Test");
}

/// Handle :test-at-cursor — test function at cursor.
pub fn handle_test_at_cursor(ctx: &mut CommandContext, state: &mut AppState) {
    let test_name = detect_test_name(ctx, state);
    let Some(cmd) = build::resolve_test_at_cursor_cmd(state.root_dir(), &test_name) else {
        report_no_cmd(ctx, "test-at-cursor");
        return;
    };
    spawn_task(ctx, state, &cmd, "Test");
}

/// :build / :test variants: start `cmd` in its results tab, report failures.
fn spawn_task(ctx: &mut CommandContext, state: &mut AppState, cmd: &str, title: &str) {
    let sink = ctx.sink().clone();
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    if let Err(e) = open_build_tab(desktop, state, &sink, cmd, title) {
        let msg = Message::error("build", e);
        sink.push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
    }
}

/// Run `cmd` in a results tab titled `title`. A previous run in that tab is
/// replaced and stopped; the tab owns the build, so closing it (or Ctrl-C in
/// it) stops the build and everything it started.
pub(crate) fn open_build_tab(
    desktop: &mut TiledWorkspace,
    state: &mut AppState,
    sink: &EventSink,
    cmd: &str,
    title: &str,
) -> Result<(), String> {
    let waker = state.ui().waker().clone().unwrap_or_else(Waker::noop);
    let task = TaskHandle::new(build::run_async(cmd, state.root_dir(), waker)?);
    close_tab(desktop, SlotId::Tools, &TabLabel::new(title));
    let view = ResultsView::for_task(
        title,
        RootPaths::from_roots(state.roots()),
        task,
        TaskKind::Build,
        state.bindings().clone(),
    );
    try_insert_tab(
        desktop,
        state,
        sink,
        SlotId::Tools,
        TabLabel::new(title),
        Box::new(view),
    );
    desktop.focus_panel(SlotId::Tools as usize);
    state.build_mut().start(title);
    Ok(())
}

fn report_no_cmd(ctx: &mut CommandContext, what: &str) {
    use txv_core::message::Message;
    let msg = Message::error("build", format!("No {what} command configured"));
    ctx.sink()
        .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
}

fn detect_run_command(root: &std::path::Path) -> String {
    if root.join("rill.toml").exists() {
        "make run".to_string()
    } else if root.join("Cargo.toml").exists() {
        "cargo run".to_string()
    } else if root.join("go.mod").exists() {
        "go run .".to_string()
    } else {
        "make run".to_string()
    }
}

/// Try to detect the test function name at the cursor position.
fn detect_test_name(ctx: &mut CommandContext, _state: &AppState) -> String {
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return String::new();
    };
    let editor = desktop
        .panel_mut(SlotId::Center as usize)
        .and_then(|p| p.active_view_mut())
        .and_then(|v| v.as_any_mut())
        .and_then(|a| a.downcast_mut::<EditorView>());
    let Some(editor) = editor else {
        return String::new();
    };
    let line = editor.editor().cursor_line();
    for i in (0..=line).rev() {
        let text = editor.editor().buf().line(i).unwrap_or_default();
        if let Some(name) = extract_test_fn_name(&text) {
            return name;
        }
    }
    String::new()
}

/// Extract test function name from a line like `fn test_foo()` or `#[test]`.
fn extract_test_fn_name(line: &str) -> Option<String> {
    let trimmed = line.trim();
    // Match "fn name(" or "pub fn name(" etc.
    if let Some(idx) = trimmed.find("fn ") {
        let rest = &trimmed[idx + 3..];
        let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        if !name.is_empty() {
            return Some(name);
        }
    }
    None
}

/// Try a Tcl proc override. Returns Some(cmd) if proc exists and returns non-empty.
fn tcl_override(script: &mut crate::scripting::ScriptEngine, proc_name: &str) -> Option<String> {
    if script.has_command(proc_name) {
        if let Ok(result) = script.eval(proc_name) {
            if !result.is_empty() {
                return Some(result);
            }
        }
    }
    None
}
