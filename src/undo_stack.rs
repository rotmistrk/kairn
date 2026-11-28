//! Snapshot-based undo/redo stack, used by the structured (JSON tree) view
//! and the CSV table view. `T` is one snapshot of the document.
//!
//! Stores document states. Position points to the state matching the current doc.
//! save_state() is called BEFORE a mutation with the current (pre-mutation) state.
//! After mutation, the doc diverges from the stack until next save_state or undo.
//!
//! History is bounded by memory, not by step count: when the snapshots hold
//! more than the byte budget, the oldest are dropped. The newest snapshot is
//! always kept, so even a document larger than the budget can undo one step.

use crate::snapshot_bytes::SnapshotBytes;

/// Bytes of snapshots one view keeps for undo.
pub const DEFAULT_BUDGET: usize = 128 * 1024 * 1024;

/// Undo stack storing document snapshots.
pub struct UndoStack<T> {
    /// History of document states, each with its size in bytes.
    snapshots: Vec<(T, usize)>,
    /// Points past the last saved "before" state. Undo goes back from here.
    position: usize,
    /// Sum of the snapshot sizes.
    bytes: usize,
    budget: usize,
}

impl<T: Clone + SnapshotBytes> UndoStack<T> {
    pub fn new() -> Self {
        Self::with_budget(DEFAULT_BUDGET)
    }

    /// A stack that keeps at most `budget` bytes of snapshots (but at least one).
    pub fn with_budget(budget: usize) -> Self {
        Self {
            snapshots: Vec::new(),
            position: 0,
            bytes: 0,
            budget,
        }
    }

    /// Save the current state before a mutation. Truncates redo history.
    pub fn save_state(&mut self, state: T) {
        self.truncate(self.position);
        self.push(state);
        self.position = self.snapshots.len();
        self.enforce_budget();
    }

    /// Called before the first undo to bookmark the current (post-mutation) state.
    pub fn bookmark_current(&mut self, state: T) {
        // Only bookmark if we're at the end (no redo available)
        if self.position == self.snapshots.len() {
            self.push(state);
            // Don't advance position — position stays pointing before the bookmark
        }
    }

    /// Move back, return the previous state.
    pub fn undo(&mut self) -> Option<&T> {
        if self.position == 0 {
            return None;
        }
        self.position -= 1;
        self.snapshots.get(self.position).map(|(s, _)| s)
    }

    /// Move forward, return the next state.
    pub fn redo(&mut self) -> Option<&T> {
        if self.position >= self.snapshots.len().saturating_sub(1) {
            return None;
        }
        self.position += 1;
        self.snapshots.get(self.position).map(|(s, _)| s)
    }

    pub fn can_undo(&self) -> bool {
        self.position > 0
    }

    pub fn can_redo(&self) -> bool {
        self.position < self.snapshots.len().saturating_sub(1)
    }

    pub fn clear(&mut self) {
        self.truncate(0);
        self.position = 0;
    }

    /// Bytes held by the snapshots now.
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    fn push(&mut self, state: T) {
        let size = state.snapshot_bytes();
        self.bytes += size;
        self.snapshots.push((state, size));
    }

    fn truncate(&mut self, len: usize) {
        for (_, size) in self.snapshots.drain(len.min(self.snapshots.len())..) {
            self.bytes -= size;
        }
    }

    /// Drop the oldest snapshots until the rest fit the budget, keeping one.
    fn enforce_budget(&mut self) {
        let mut excess = 0;
        let mut kept = self.bytes;
        while kept > self.budget && excess + 1 < self.snapshots.len() {
            kept -= self.snapshots[excess].1;
            excess += 1;
        }
        if excess > 0 {
            self.snapshots.drain(..excess);
            self.bytes = kept;
            self.position -= excess;
        }
    }
}

impl<T: Clone + SnapshotBytes> Default for UndoStack<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "undo_stack_tests.rs"]
mod tests;
