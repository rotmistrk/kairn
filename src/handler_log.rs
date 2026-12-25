//! Handler for M-x log — opens git commit log in the tools panel.
//!
//! `:log` every workspace repository · `:log %` the active file's history ·
//! `:log <branch>` / `:log --all` · `:log -r <repo> [...]` one repository,
//! named as elsewhere (the root's label, or `libs/shared`).

use std::path::PathBuf;

use txv_core::cell::Color;
use txv_core::message::Message;
use txv_core::program::CommandContext;

use crate::desktop::{close_tab, SlotId};
use crate::git_log_request::LogRequest;
use crate::git_repo::workspace_git_roots;
use crate::handler::{downcast_desktop, AppState};
use crate::handler_evict::try_insert_tab;
use crate::handler_exec_edit::push_status;
use crate::open_files::active_file;
use crate::root_paths::RootPaths;
use crate::views::git_log::GitLogView;
use txv_widgets::TabLabel;

/// Open the git log viewer as a singleton tab in the tools panel.
pub fn open_git_log(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    let repos = repo_choices(state);
    let (repo_name, rest) = split_repo_arg(arg);
    let repo = match repo_name.map(|name| find_repo(&repos, name)) {
        None => None,
        Some(Ok(repo)) => Some(repo),
        Some(Err(e)) => {
            push_status(ctx, Message::warn("log", e));
            return;
        }
    };
    let sink = ctx.sink().clone();
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let file = if rest == "%" {
        active_file(desktop)
    } else {
        None
    };
    let branch = (!rest.is_empty() && rest != "%").then(|| rest.to_string());
    let request = LogRequest::new(colored_roots(state), state.settings().log_pages())
        .with_branch(branch)
        .with_file(file)
        .with_repo(repo)
        .with_scan_limits(state.scripting().scan_limits());
    close_tab(desktop, SlotId::Tools, &TabLabel::new("Log"));
    let mut view = GitLogView::new(request, repos, state.bindings().clone());
    view.set_current_base(state.diff_base.clone());
    try_insert_tab(
        desktop,
        state,
        &sink,
        SlotId::Tools,
        TabLabel::new("Log"),
        Box::new(view),
    );
    desktop.focus_panel(SlotId::Tools as usize);
}

/// Every workspace root with its badge colour.
fn colored_roots(state: &AppState) -> Vec<(PathBuf, Color)> {
    state
        .roots()
        .all()
        .iter()
        .map(|r| (r.path().to_path_buf(), r.color()))
        .collect()
}

/// Every workspace repository with its name, for `-r` and the `r` key.
fn repo_choices(state: &AppState) -> Vec<(PathBuf, String)> {
    let paths = RootPaths::from_roots(state.roots());
    let roots: Vec<PathBuf> = state.roots().all().iter().map(|r| r.path().to_path_buf()).collect();
    workspace_git_roots(&roots, &state.scripting().scan_limits())
        .into_iter()
        .map(|repo| {
            let name = paths.repo_name(&repo);
            (repo, name)
        })
        .collect()
}

/// `-r <name> rest` → (Some(name), rest); otherwise (None, arg).
fn split_repo_arg(arg: &str) -> (Option<&str>, &str) {
    let arg = arg.trim();
    let Some(after) = arg.strip_prefix("-r ") else {
        return (None, arg);
    };
    let after = after.trim_start();
    match after.split_once(' ') {
        Some((name, rest)) => (Some(name), rest.trim()),
        None => (Some(after), ""),
    }
}

/// The repository called `name`: its full name, or its directory name when
/// that is unique.
fn find_repo(repos: &[(PathBuf, String)], name: &str) -> Result<PathBuf, String> {
    if let Some((repo, _)) = repos.iter().find(|(_, n)| n == name) {
        return Ok(repo.clone());
    }
    let by_dir: Vec<&PathBuf> = repos
        .iter()
        .filter(|(r, _)| r.file_name().is_some_and(|d| d == name))
        .map(|(r, _)| r)
        .collect();
    match by_dir.as_slice() {
        [one] => Ok((*one).clone()),
        [] => {
            let names: Vec<&str> = repos.iter().map(|(_, n)| n.as_str()).collect();
            Err(format!("no repository '{name}' (have: {})", names.join(", ")))
        }
        _ => Err(format!("'{name}' names several repositories; use the full name")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_argument_is_optional_and_combines_with_branch() {
        assert_eq!(split_repo_arg("-r txv-rs main"), (Some("txv-rs"), "main"));
        assert_eq!(split_repo_arg("-r libs/shared"), (Some("libs/shared"), ""));
        assert_eq!(split_repo_arg("--all"), (None, "--all"));
        assert_eq!(split_repo_arg(""), (None, ""));
    }

    #[test]
    fn repo_found_by_name_or_unique_directory() {
        let repos = vec![
            (PathBuf::from("/w/kairn"), "kairn".to_string()),
            (PathBuf::from("/w/libs/shared"), "libs/shared".to_string()),
        ];
        assert_eq!(find_repo(&repos, "libs/shared"), Ok(PathBuf::from("/w/libs/shared")));
        assert_eq!(find_repo(&repos, "shared"), Ok(PathBuf::from("/w/libs/shared")));
        assert!(find_repo(&repos, "nope").is_err_and(|e| e.contains("kairn, libs/shared")));
    }
}
