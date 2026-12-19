//! The gutter signs of an editor tab: git changes on the left, problems
//! (from the language server, else from diagram blocks) on the right.

use txv_core::prelude::*;

use super::delegate::KairnDelegate;
use super::delegate_diff::diag_marker_style;
use crate::app_palette::app_palette;
use crate::gutter_signs::GutterSign;

impl KairnDelegate {
    /// The git change sign of `line`.
    pub(super) fn git_sign(&self, line: usize) -> Option<(char, Style)> {
        if !self.show_gutter_signs() {
            return None;
        }
        let app = app_palette();
        self.gutter_signs
            .iter()
            .find(|(l, _)| *l == line)
            .map(|(_, s)| match s {
                GutterSign::Added => ('▎', app.diff().added()),
                GutterSign::Modified => ('▎', app.git().modified()),
                GutterSign::Deleted => ('▸', app.diff().deleted()),
            })
    }

    /// The problem sign of `line`: the language server's, else a diagram's.
    pub(super) fn problem_sign(&self, line: usize) -> Option<(char, Style)> {
        if !self.show_gutter_signs() {
            return None;
        }
        let sev = self
            .diagnostic_severity_at(line)
            .or_else(|| self.md_diagrams.lang().sign(line))?;
        Some(('●', diag_marker_style(sev)))
    }
}
