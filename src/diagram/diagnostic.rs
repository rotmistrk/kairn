//! A problem found in diagram text, with where it is.

/// How bad a diagnostic is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// The text cannot be understood here.
    Error,
    /// Understood, but something is ignored or unusual.
    Warning,
}

/// A problem at `line` (0-based, in the block's text), columns `start..end`
/// (characters).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    line: usize,
    start: usize,
    end: usize,
    severity: Severity,
    message: String,
}

impl Diagnostic {
    pub fn error(line: usize, range: (usize, usize), message: impl Into<String>) -> Self {
        Self::new(Severity::Error, line, range, message)
    }

    pub fn warning(line: usize, range: (usize, usize), message: impl Into<String>) -> Self {
        Self::new(Severity::Warning, line, range, message)
    }

    fn new(severity: Severity, line: usize, range: (usize, usize), message: impl Into<String>) -> Self {
        Self {
            line,
            start: range.0,
            end: range.1,
            severity,
            message: message.into(),
        }
    }

    pub fn line(&self) -> usize {
        self.line
    }
    pub fn start(&self) -> usize {
        self.start
    }
    pub fn end(&self) -> usize {
        self.end
    }
    pub fn severity(&self) -> Severity {
        self.severity
    }
    pub fn message(&self) -> &str {
        &self.message
    }
}
