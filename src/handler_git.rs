//! Git command handlers — stage, unstage, untrack, commit.

use std::path::{Path, PathBuf};

use txv_core::message::Message;
use txv_core::program::CommandContext;

use crate::commands::*;
use crate::git_ops::{git_commit, git_stage, git_unstage, git_untrack, has_staged_changes};
use crate::git_repo::workspace_git_roots;
use crate::handler::AppState;
use crate::root_paths::RootPaths;

/// A path from the git panel (absolute) or a user (relative to the project root).
fn resolve(state: &AppState, path: &str) -> PathBuf {
    let p = Path::new(path);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        state.root_dir().join(p)
    }
}

/// Run a per-file git operation on the file's own repository.
fn handle_git_op(ctx: &mut CommandContext, state: &AppState, op: fn(&Path) -> Result<(), String>, verb: &str) {
    let Some(arg) = ctx.data().as_ref().and_then(|d| d.downcast_ref::<String>()) else {
        return;
    };
    let path = resolve(state, arg);
    let shown = RootPaths::from_roots(state.roots()).display(&path);
    let msg = match op(&path) {
        Ok(()) => Message::info("git", format!("{verb}: {shown}")),
        Err(e) => Message::error("git", e),
    };
    ctx.sink()
        .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
}

pub fn handle_git_stage(ctx: &mut CommandContext, state: &AppState) {
    handle_git_op(ctx, state, git_stage, "Staged");
}

pub fn handle_git_unstage(ctx: &mut CommandContext, state: &AppState) {
    handle_git_op(ctx, state, git_unstage, "Unstaged");
}

pub fn handle_git_untrack(ctx: &mut CommandContext, state: &AppState) {
    handle_git_op(ctx, state, git_untrack, "Untracked");
}

pub fn handle_git_commit(ctx: &mut CommandContext, state: &AppState) {
    let Some(boxed) = ctx.data().as_ref() else {
        return;
    };
    let Some(msg) = boxed.downcast_ref::<String>() else {
        return;
    };
    if msg.is_empty() {
        return;
    }
    let report = commit_staged(state, msg);
    ctx.sink()
        .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(report)));
}

/// Commit in every workspace repository that has staged changes.
fn commit_staged(state: &AppState, msg: &str) -> Message {
    let roots: Vec<PathBuf> = state.roots().all().iter().map(|r| r.path().to_path_buf()).collect();
    let paths = RootPaths::from_roots(state.roots());
    let mut committed = Vec::new();
    for repo in workspace_git_roots(&roots) {
        match has_staged_changes(&repo) {
            Ok(false) => continue,
            Ok(true) => {}
            Err(e) => return Message::error("git", e),
        }
        if let Err(e) = git_commit(&repo, msg) {
            return Message::error("git", e);
        }
        committed.push(paths.display(&repo));
    }
    if committed.is_empty() {
        Message::warn("git", "Nothing staged to commit")
    } else {
        Message::info("git", format!("Committed in {}: {msg}", committed.join(", ")))
    }
}

pub fn handle_git_commit_prompt(ctx: &mut CommandContext, _state: &AppState) {
    let prefill = "git-commit ".to_string();
    ctx.sink().push_command(CM_COMMAND_PREFILL, Some(Box::new(prefill)));
}

pub fn handle_git_set_base(ctx: &mut CommandContext, state: &mut AppState) {
    let payload = ctx
        .data()
        .as_ref()
        .and_then(|d| d.downcast_ref::<Option<(PathBuf, String)>>())
        .cloned()
        .unwrap_or(None);

    let msg = match &payload {
        Some((root, hash)) => {
            state.diff_base.insert(root.clone(), hash.clone());
            Message::info("git", format!("Diff base set to {hash}"))
        }
        None => {
            state.diff_base.clear();
            Message::info("git", "Diff base reset to HEAD".to_string())
        }
    };
    ctx.sink()
        .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
    // Notify views via a DIFFERENT command (non-reentrant)
    ctx.sink()
        .push_broadcast(CM_GIT_BASE_CHANGED, Some(Box::new(state.diff_base.clone())));
}
