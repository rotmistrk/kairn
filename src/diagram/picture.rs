//! What a diagram block turns into: its picture and how well it parsed.

use super::canvas::Canvas;
use super::diagnostic::Severity;
use super::fence::Kind;
use super::seq::{parse::parse, render::render};

/// A drawn block.
#[derive(Debug, Clone)]
pub struct Picture {
    canvas: Canvas,
    errors: usize,
    warnings: usize,
    first_error: Option<String>,
}

impl Picture {
    /// Draw the body (`text`, the lines between the fences) of a block of `kind`.
    pub fn draw(kind: Kind, text: &str) -> Self {
        match kind {
            Kind::Sequence => {
                let parsed = parse(text);
                let of = |s| parsed.diagnostics().iter().filter(|d| d.severity() == s).count();
                let first_error = parsed
                    .diagnostics()
                    .iter()
                    .find(|d| d.severity() == Severity::Error)
                    .map(|d| format!("line {}: {}", d.line() + 1, d.message()));
                Self {
                    canvas: render(parsed.model()),
                    errors: of(Severity::Error),
                    warnings: of(Severity::Warning),
                    first_error,
                }
            }
        }
    }

    pub fn canvas(&self) -> &Canvas {
        &self.canvas
    }

    pub fn errors(&self) -> usize {
        self.errors
    }

    pub fn warnings(&self) -> usize {
        self.warnings
    }

    /// The first error as "line N: what", if any.
    pub fn first_error(&self) -> Option<&str> {
        self.first_error.as_deref()
    }

    /// True when there is something to show: a picture was drawn.
    pub fn is_drawn(&self) -> bool {
        self.canvas.height() > 0
    }
}

#[cfg(test)]
#[path = "picture_tests.rs"]
mod tests;
