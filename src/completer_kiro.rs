//! Kiro command completions: --agent=<agent> (fuzzy), --name=<closed tab> (fuzzy), options.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use txv_core::complete::CompletionVisitor;

use crate::completer_entry::Entry;
use crate::completer_kiro_names::{complete_kiro_names, fuzzy_matches};
use crate::completer_kiro_sessions::complete_kiro_sessions;
use crate::kiro_registry::NamedTabs;
use crate::kiro_session_list::KiroSessionList;

/// What `kiro` completion reads: kairn's named tabs and Kiro's sessions.
pub(crate) struct KiroLists<'a> {
    names: &'a NamedTabs,
    sessions: &'a KiroSessionList,
}

impl<'a> KiroLists<'a> {
    pub(crate) fn new(names: &'a NamedTabs, sessions: &'a KiroSessionList) -> Self {
        Self { names, sessions }
    }
}

/// Kiro sub-argument completions: --agent=<name>, --resume, --tui.
pub(crate) fn complete_kiro(
    sub: &str,
    root: &Path,
    lists: &KiroLists<'_>,
    visitor: &mut CompletionVisitor<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    // Only the last word is completed: `--agent=x --name=` completes the name.
    let (before, last) = sub.rsplit_once(' ').map_or(("", sub), |(b, l)| (b, l));
    if !before.is_empty() {
        return complete_kiro(last, root, lists, &mut |e| {
            let prefixed = Entry {
                text: e.text().replacen("kiro ", &format!("kiro {before} "), 1),
                display: e.display().to_string(),
                kind: "option",
            };
            visitor(&prefixed)
        });
    }
    if let Some(partial) = sub.strip_prefix("--name=") {
        return complete_kiro_names(partial, lists.names, "kiro", visitor);
    }
    if let Some(partial) = sub.strip_prefix("--resume-id=") {
        return complete_kiro_sessions(partial, lists.sessions, lists.names, visitor);
    }
    if let Some(partial) = sub.strip_prefix("--agent=") {
        return complete_kiro_agents(partial, root, visitor);
    }
    const KIRO_OPTS: &[&str] = &["--agent=", "--name=", "--new", "--resume", "--resume-id=", "--tui"];
    for o in KIRO_OPTS.iter().filter(|o| o.starts_with(sub)) {
        let e = Entry {
            text: format!("kiro {o}"),
            display: o.to_string(),
            kind: "option",
        };
        if !visitor(&e)? {
            break;
        }
    }
    Ok(())
}

/// `claude` completions: `--name=<closed tab>` and the options kairn takes itself.
pub(crate) fn complete_claude(
    sub: &str,
    names: &NamedTabs,
    visitor: &mut CompletionVisitor<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(partial) = sub.strip_prefix("--name=") {
        return complete_kiro_names(partial, names, "claude", visitor);
    }
    for o in ["--name=", "--new"].iter().filter(|o| o.starts_with(sub)) {
        let e = Entry {
            text: format!("claude {o}"),
            display: o.to_string(),
            kind: "option",
        };
        if !visitor(&e)? {
            break;
        }
    }
    Ok(())
}

/// Complete agent names by scanning ~/.kiro/agents/ and .kiro/agents/.
fn complete_kiro_agents(
    partial: &str,
    root: &Path,
    visitor: &mut CompletionVisitor<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut names = collect_agent_names(root);
    names.sort();
    let needle = partial.to_lowercase();
    for name in names.iter().filter(|n| fuzzy_matches(n, &needle)) {
        let e = Entry {
            text: format!("kiro --agent={name}"),
            display: name.clone(),
            kind: "agent",
        };
        if !visitor(&e)? {
            break;
        }
    }
    Ok(())
}

fn collect_agent_names(root: &Path) -> Vec<String> {
    let mut names = Vec::new();
    let home = env::var("HOME").unwrap_or_default();
    let dirs = [PathBuf::from(&home).join(".kiro/agents"), root.join(".kiro/agents")];
    for dir in &dirs {
        scan_agents_dir(dir, &mut names);
    }
    names
}

fn scan_agents_dir(dir: &Path, names: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Some(name) = read_agent_name(&path) {
            if !name.starts_with("kairn-") && !names.contains(&name) {
                names.push(name);
            }
        }
    }
}

fn read_agent_name(path: &Path) -> Option<String> {
    let content = fs::read_to_string(path).ok()?;
    let val: serde_json::Value = serde_json::from_str(&content).ok()?;
    val.get("name").and_then(|n| n.as_str()).map(String::from)
}
