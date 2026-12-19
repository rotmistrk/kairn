//! Language help for the diagram blocks of one tab: token colours and
//! underlined problems for blocks shown as text, gutter signs, and the
//! problems for the Problems list. Rebuilt when the text or a block's
//! state changes; the editor reads it while drawing.

use std::collections::BTreeMap;

use txv_edit::view::delegate::{DecorationStyle, HighlightRange, LineDecoration};

use super::delegate_diff::diag_underline_style;
use super::md_diagram_styles::DiagramStyles;
use crate::diagram::diagnostic::Severity as DiagramSeverity;
use crate::diagram::fence::Block;
use crate::diagram::picture::Picture;
use crate::lsp::diagnostics::{Diagnostic, Severity};

/// What the editor shows of the diagram text, by line of the file.
#[derive(Default)]
pub struct DiagramLang {
    ranges: Vec<Vec<HighlightRange>>,
    decorations: Vec<Vec<LineDecoration>>,
    signs: BTreeMap<usize, Severity>,
    problems: Vec<Diagnostic>,
}

fn severity(s: DiagramSeverity) -> Severity {
    match s {
        DiagramSeverity::Error => Severity::Error,
        DiagramSeverity::Warning => Severity::Warning,
    }
}

impl DiagramLang {
    /// From the blocks of a file of `lines` lines; `as_text(block)` says
    /// whether a block is shown as text (else as a picture).
    pub fn build(blocks: &[(Block, Picture)], lines: usize, as_text: &dyn Fn(&Block, &Picture) -> bool) -> Self {
        let mut me = Self {
            ranges: (0..lines).map(|_| Vec::new()).collect(),
            decorations: (0..lines).map(|_| Vec::new()).collect(),
            ..Self::default()
        };
        let styles = DiagramStyles::from_palette();
        for (block, picture) in blocks {
            let text = as_text(block, picture);
            if text {
                me.colour(block, picture, &styles);
            }
            me.problems_of(block, picture, text);
        }
        me
    }

    fn colour(&mut self, block: &Block, picture: &Picture, styles: &DiagramStyles) {
        for span in picture.spans() {
            if let Some(row) = self.ranges.get_mut(block.open() + 1 + span.line()) {
                row.push(HighlightRange::new(span.start(), span.end(), styles.token(span.role())));
            }
        }
    }

    /// Problems of `block`: underlined when it is text, a gutter sign on
    /// its line (on the fence line when it is a picture), a Problems entry.
    fn problems_of(&mut self, block: &Block, picture: &Picture, as_text: bool) {
        for d in picture.diagnostics() {
            let line = block.open() + 1 + d.line();
            let sev = severity(d.severity());
            let at = if as_text {
                line
            } else {
                block.open()
            };
            let worst = self.signs.get(&at).is_some_and(|s| *s == Severity::Error);
            if !worst {
                self.signs.insert(at, sev);
            }
            if as_text && d.start() < d.end() {
                let colour = diag_underline_style(sev).fg();
                if let Some(row) = self.decorations.get_mut(line) {
                    row.push(LineDecoration::new(
                        d.start(),
                        d.end(),
                        DecorationStyle::Squiggly(colour),
                    ));
                }
            }
            let message = format!("diagram: {}", d.message());
            self.problems
                .push(Diagnostic::new(line, d.start(), d.end(), sev, message));
        }
    }

    pub fn ranges(&self, line: usize) -> &[HighlightRange] {
        self.ranges.get(line).map_or(&[], Vec::as_slice)
    }

    pub fn decorations(&self, line: usize) -> &[LineDecoration] {
        self.decorations.get(line).map_or(&[], Vec::as_slice)
    }

    pub fn sign(&self, line: usize) -> Option<Severity> {
        self.signs.get(&line).copied()
    }

    pub fn problems(&self) -> &[Diagnostic] {
        &self.problems
    }
}
