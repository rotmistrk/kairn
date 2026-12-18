//! What a tolerant parser returns: the model of what it understood, the
//! problems it found and the token spans it saw. Parsing never fails.

use super::diagnostic::{Diagnostic, Severity};
use super::span::{Span, TokenRole};

/// Result of parsing diagram text into a model `M`.
#[derive(Debug)]
pub struct Parsed<M> {
    pub(crate) model: M,
    pub(crate) diagnostics: Vec<Diagnostic>,
    pub(crate) spans: Vec<Span>,
}

impl<M> Parsed<M> {
    pub fn new(model: M) -> Self {
        Self {
            model,
            diagnostics: Vec::new(),
            spans: Vec::new(),
        }
    }

    pub fn model(&self) -> &M {
        &self.model
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    pub fn spans(&self) -> &[Span] {
        &self.spans
    }

    /// True when any diagnostic is an error.
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.severity() == Severity::Error)
    }

    pub(crate) fn span(&mut self, line: usize, range: (usize, usize), role: TokenRole) {
        if range.0 < range.1 {
            self.spans.push(Span::new(line, range, role));
        }
    }

    pub(crate) fn error(&mut self, line: usize, range: (usize, usize), message: impl Into<String>) {
        self.diagnostics.push(Diagnostic::error(line, range, message));
    }

    pub(crate) fn warn(&mut self, line: usize, range: (usize, usize), message: impl Into<String>) {
        self.diagnostics.push(Diagnostic::warning(line, range, message));
    }
}
