//! Evaluate a config file command by command, so one bad line is reported
//! with its file and line and the rest of the file still runs.

use std::path::Path;

use rusticle::error::TclError;
use rusticle::interpreter::Interpreter;
use rusticle::parser::Parser;

/// Run `content` (read from `path`) one top-level command at a time.
/// Returns one "path:line: message" per failing command.
pub fn eval_reporting(interp: &mut Interpreter, path: &Path, content: &str) -> Vec<String> {
    let starts = match command_lines(content) {
        Ok(starts) => starts,
        Err(e) => return vec![format!("{}: {e}", path.display())],
    };
    let lines: Vec<&str> = content.lines().collect();
    let mut errors = Vec::new();
    for (i, start) in starts.iter().enumerate() {
        let end = starts.get(i + 1).map_or(lines.len() + 1, |next| *next);
        let chunk = lines.get(start - 1..end - 1).unwrap_or(&[]).join("\n");
        if let Err(e) = interp.eval(&chunk) {
            errors.push(format!("{}:{}: {}", path.display(), error_line(*start, &e), e.message));
        }
    }
    errors
}

/// The file line of `e` raised by the command starting at line `start`: the
/// line of the innermost failing command (counted inside the command), else
/// the command's first line.
fn error_line(start: usize, e: &TclError) -> usize {
    match e.location.as_ref().map(|l| l.line) {
        Some(line) if line > 0 => start + line - 1,
        _ => start,
    }
}

/// The 1-based lines where top-level commands start (each once, in order).
fn command_lines(content: &str) -> Result<Vec<usize>, String> {
    let parsed = Parser::parse(content).map_err(|e| e.message)?;
    let mut starts: Vec<usize> = parsed.commands.iter().map(|c| c.line.max(1)).collect();
    starts.dedup();
    Ok(starts)
}

#[cfg(test)]
#[path = "load_report_tests.rs"]
mod tests;
