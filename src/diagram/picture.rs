//! What a diagram block turns into: its picture and how well it parsed.

use super::canvas::Canvas;
use super::class::parse::parse as class_parse;
use super::deps::parse::parse as deps_parse;
use super::diagnostic::{Diagnostic, Severity};
use super::er::parse::parse as er_parse;
use super::fence::Kind;
use super::flow::parse::parse as flow_parse;
use super::graph::model::Graph;
use super::graph::render::render as graph_render;
use super::graph::render_lr::render_lr;
use super::seq::{parse::parse as seq_parse, render::render as seq_render};
use super::span::Span;

/// A drawn block.
#[derive(Debug, Clone)]
pub struct Picture {
    canvas: Canvas,
    /// What the parser saw: token spans and problems, by line of the body.
    spans: Vec<Span>,
    diagnostics: Vec<Diagnostic>,
    errors: usize,
    warnings: usize,
    first_error: Option<String>,
}

impl Picture {
    /// Draw the body (`text`, the lines between the fences) of a block of `kind`.
    pub fn draw(kind: Kind, text: &str) -> Self {
        match kind {
            Kind::Sequence => {
                let parsed = seq_parse(text);
                Self::from(seq_render(parsed.model()), (parsed.diagnostics(), parsed.spans()))
            }
            Kind::Flow => {
                let parsed = flow_parse(text);
                Self::from(draw_graph(parsed.model()), (parsed.diagnostics(), parsed.spans()))
            }
            Kind::Er => {
                let parsed = er_parse(text);
                Self::from(draw_graph(parsed.model()), (parsed.diagnostics(), parsed.spans()))
            }
            Kind::Class => {
                let parsed = class_parse(text);
                Self::from(draw_graph(parsed.model()), (parsed.diagnostics(), parsed.spans()))
            }
            Kind::Deps { left_to_right } => {
                let mut parsed = deps_parse(text);
                parsed.model.set_left_to_right(left_to_right);
                Self::from(draw_graph(parsed.model()), (parsed.diagnostics(), parsed.spans()))
            }
        }
    }

    fn from(canvas: Canvas, seen: (&[Diagnostic], &[Span])) -> Self {
        let (diagnostics, spans) = seen;
        let of = |s| diagnostics.iter().filter(|d| d.severity() == s).count();
        // The first error, else the first warning.
        let first = diagnostics
            .iter()
            .find(|d| d.severity() == Severity::Error)
            .or_else(|| diagnostics.first());
        let first_error = first.map(|d| format!("line {}: {}", d.line() + 1, d.message()));
        Self {
            canvas,
            spans: spans.to_vec(),
            diagnostics: diagnostics.to_vec(),
            errors: of(Severity::Error),
            warnings: of(Severity::Warning),
            first_error,
        }
    }

    /// Token spans of the body, for highlighting it as text.
    pub fn spans(&self) -> &[Span] {
        &self.spans
    }

    /// Problems found in the body.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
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

    /// The first error (else the first warning) as "line N: what".
    pub fn first_error(&self) -> Option<&str> {
        self.first_error.as_deref()
    }

    /// True when there is something to show: a picture was drawn.
    pub fn is_drawn(&self) -> bool {
        self.canvas.height() > 0
    }
}

/// A graph in the direction it asks for.
fn draw_graph(graph: &Graph) -> Canvas {
    if graph.left_to_right() {
        render_lr(graph)
    } else {
        graph_render(graph)
    }
}

#[cfg(test)]
#[path = "picture_tests.rs"]
mod tests;
