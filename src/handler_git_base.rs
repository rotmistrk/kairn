//! Diff baselines per repository: requests from the log (b/B/t/T),
//! `:git-base` and Tcl `git base`, applied to `AppState::diff_base` and
//! broadcast as CM_GIT_BASE_CHANGED.

use std::path::{Path, PathBuf};

use git2::{Repository, Sort};
use txv_core::message::Message;
use txv_core::program::CommandContext;

use crate::commands::{BaseChange, CM_GIT_BASE_CHANGED};
use crate::git_repo::{repo_key, workspace_git_roots};
use crate::handler::AppState;

/// Build a change from a repository (optional) and a commit (optional):
/// no commit clears every baseline; no repository means the workspace
/// repository that has the commit.
pub(crate) fn base_change_for(
    state: &AppState,
    repo: Option<&str>,
    commit: Option<&str>,
) -> Result<BaseChange, String> {
    let Some(commit) = commit else {
        return Ok(BaseChange::ClearAll);
    };
    let repo = match repo {
        Some(r) => state.root_dir().join(r),
        None => repo_with_commit(&workspace_repos(state), commit)
            .ok_or_else(|| format!("no workspace repository has commit {commit}"))?,
    };
    Ok(BaseChange::Set {
        repo,
        commit: commit.to_string(),
    })
}

/// CM_GIT_SET_BASE: apply the change, report it, broadcast the baselines.
pub fn handle_git_set_base(ctx: &mut CommandContext, state: &mut AppState) {
    let Some(change) = ctx
        .data()
        .as_ref()
        .and_then(|d| d.downcast_ref::<BaseChange>())
        .cloned()
    else {
        return;
    };
    let msg = Message::info("git", apply(state, change));
    ctx.sink()
        .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
    ctx.sink()
        .push_broadcast(CM_GIT_BASE_CHANGED, Some(Box::new(state.diff_base.clone())));
}

/// Apply `change`; returns the message describing the new baselines.
fn apply(state: &mut AppState, change: BaseChange) -> String {
    match change {
        BaseChange::Set { repo, commit } => {
            let text = format!("Baseline: {} at {commit}", repo_name(&repo));
            state.diff_base.insert(repo_key(&repo), commit);
            text
        }
        BaseChange::Clear { repo } => {
            state.diff_base.remove(&repo_key(&repo));
            format!("Baseline cleared: {}", repo_name(&repo))
        }
        BaseChange::Snapshot { repo, commit, time } => snapshot(state, &repo, commit, time),
        BaseChange::ClearAll => {
            state.diff_base.clear();
            "Baselines cleared".to_string()
        }
    }
}

/// `repo` at `commit`; every other repository at its last commit not newer
/// than `time`, or without a baseline if it has none that old.
fn snapshot(state: &mut AppState, repo: &Path, commit: String, time: i64) -> String {
    let chosen = repo_key(repo);
    let mut parts = vec![format!("{} {commit}", repo_name(repo))];
    for other in workspace_repos(state).into_iter().map(|r| repo_key(&r)) {
        if other == chosen {
            continue;
        }
        match last_commit_at(&other, time) {
            Some(c) => {
                parts.push(format!("{} {c}", repo_name(&other)));
                state.diff_base.insert(other, c);
            }
            None => {
                parts.push(format!("{} (none that old)", repo_name(&other)));
                state.diff_base.remove(&other);
            }
        }
    }
    state.diff_base.insert(chosen, commit);
    format!("Baselines: {}", parts.join(", "))
}

fn workspace_repos(state: &AppState) -> Vec<PathBuf> {
    let roots: Vec<PathBuf> = state.roots().all().iter().map(|r| r.path().to_path_buf()).collect();
    workspace_git_roots(&roots, &state.scripting().scan_limits())
}

/// Short id of the newest commit on HEAD's history not newer than `time`.
fn last_commit_at(repo_dir: &Path, time: i64) -> Option<String> {
    let repo = Repository::open(repo_dir).ok()?;
    let mut walk = repo.revwalk().ok()?;
    walk.set_sorting(Sort::TIME).ok()?;
    walk.push_head().ok()?;
    let found = walk
        .filter_map(Result::ok)
        .find(|oid| repo.find_commit(*oid).is_ok_and(|c| c.time().seconds() <= time));
    found.map(|oid| oid.to_string().chars().take(7).collect())
}

fn repo_with_commit(repos: &[PathBuf], commit: &str) -> Option<PathBuf> {
    repos.iter().find_map(|dir| {
        let repo = Repository::open(dir).ok()?;
        repo.revparse_single(commit).ok().map(|_| dir.clone())
    })
}

fn repo_name(repo: &Path) -> String {
    repo.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| repo.display().to_string())
}
