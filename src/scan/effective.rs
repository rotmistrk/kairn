//! The settings in force for one root, with the layer that set each.

use std::time::Duration;

use super::change::{Change, ListOp};
use super::entry_match::any_matches;
use super::groups::expand;
use super::layer::Layer;

/// Resolved scan settings of a root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effective {
    ignore: Vec<String>,
    hide: Vec<String>,
    repos_depth: u32,
    poll: Option<Duration>,
    tree_depth: Option<u32>,
    budget: (Duration, usize),
    warn: bool,
    origin: Vec<(&'static str, Layer)>,
}

impl Default for Effective {
    fn default() -> Effective {
        Effective {
            ignore: Vec::new(),
            hide: Vec::new(),
            repos_depth: 3,
            poll: Some(Duration::from_secs(10)),
            tree_depth: None,
            budget: (Duration::from_secs(2), 50_000),
            warn: true,
            origin: Vec::new(),
        }
    }
}

impl Effective {
    pub fn ignore(&self) -> &[String] {
        &self.ignore
    }
    pub fn hide(&self) -> &[String] {
        &self.hide
    }
    pub fn repos_depth(&self) -> u32 {
        self.repos_depth
    }
    pub fn poll(&self) -> Option<Duration> {
        self.poll
    }
    pub fn tree_depth(&self) -> Option<u32> {
        self.tree_depth
    }
    pub fn budget(&self) -> (Duration, usize) {
        self.budget
    }
    pub fn warn(&self) -> bool {
        self.warn
    }

    /// The layer that last changed `option`, if any did.
    pub fn origin(&self, option: &str) -> Option<Layer> {
        self.origin.iter().find(|(o, _)| *o == option).map(|(_, l)| *l)
    }

    /// True when the relative path `rel` is in the ignore list.
    pub fn is_ignored(&self, rel: &str) -> bool {
        any_matches(&self.ignore, rel)
    }

    /// True when the relative path `rel` is in the hide list.
    pub fn is_hidden(&self, rel: &str) -> bool {
        any_matches(&self.hide, rel)
    }

    /// Applies `change` made by `layer`. An unknown group is an `Err`.
    pub fn apply(&mut self, change: &Change, layer: Layer) -> Result<(), String> {
        match change {
            Change::Ignore(op) => self.ignore = edit(&self.ignore, op)?,
            Change::Hide(op) => self.hide = edit(&self.hide, op)?,
            Change::ReposDepth(n) => self.repos_depth = *n,
            Change::Poll(p) => self.poll = *p,
            Change::TreeDepth(d) => self.tree_depth = *d,
            Change::Budget(t, n) => self.budget = (*t, *n),
            Change::Warn(w) => self.warn = *w,
        }
        self.origin.retain(|(o, _)| *o != change.option());
        self.origin.push((change.option(), layer));
        Ok(())
    }
}

fn edit(list: &[String], op: &ListOp) -> Result<Vec<String>, String> {
    Ok(match op {
        ListOp::Set(items) => dedup(expand(items)?),
        ListOp::Add(items) => dedup(list.iter().cloned().chain(expand(items)?).collect()),
        ListOp::Del(items) => {
            let gone = expand(items)?;
            list.iter().filter(|e| !gone.contains(e)).cloned().collect()
        }
    })
}

fn dedup(items: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in items {
        if !out.contains(&item) {
            out.push(item);
        }
    }
    out
}
