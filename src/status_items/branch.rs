//! CtxBranchItem — git branch of the active file's repository.

use txv_core::prelude::*;

use super::helpers::{draw_label, indicator_state, sync_bounds};
use crate::commands::{ViewContext, CM_CONTEXT_UPDATE};
use crate::glyphs::glyphs;

/// Shows the branch from each context update; hidden outside a repository.
pub struct CtxBranchItem {
    state: ViewState,
    label: String,
}

impl Default for CtxBranchItem {
    fn default() -> Self {
        Self::new()
    }
}

impl CtxBranchItem {
    pub fn new() -> Self {
        Self {
            state: indicator_state(0),
            label: String::new(),
        }
    }

    fn set_branch(&mut self, branch: &str) {
        let label = if branch.is_empty() {
            String::new()
        } else {
            // `~` toggles bold in status labels; show a literal one doubled.
            format!("{} {}", glyphs().branch, branch.replace('~', "~~"))
        };
        if label != self.label {
            self.label = label;
            sync_bounds(&mut self.state, &self.label);
            self.state.mark_dirty();
        }
    }
}

impl View for CtxBranchItem {
    delegate_view_state!(state, override { draw, handle });

    fn draw(&mut self) {
        draw_label(&mut self.state, &self.label);
    }

    fn handle(&mut self, event: &Event) -> HandleResult {
        if let Event::Command {
            id: CM_CONTEXT_UPDATE,
            data,
            ..
        } = event
        {
            if let Some(vc) = data.as_ref().and_then(|d| d.downcast_ref::<ViewContext>()) {
                self.set_branch(vc.git_branch());
            }
        }
        HandleResult::Ignored
    }
}
