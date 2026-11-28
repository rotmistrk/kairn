//! Payload of CM_GIT_SET_BASE: how the diff baselines change.
//!
//! Baselines are per repository (keyed by its working tree): the Git panel
//! compares each repository against its own baseline commit.

use std::path::PathBuf;

/// A change to the per-repository diff baselines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BaseChange {
    /// Compare `repo` against `commit` (log `b`, `:git-base`).
    Set { repo: PathBuf, commit: String },
    /// Compare `repo` against its working tree again (log `B`).
    Clear { repo: PathBuf },
    /// `repo` at `commit`, and every other workspace repository at its last
    /// commit not newer than `time` (Unix seconds): the workspace as it was
    /// then (log `t`).
    Snapshot { repo: PathBuf, commit: String, time: i64 },
    /// No baselines (log `T`, `:git-base` with no argument).
    ClearAll,
}
