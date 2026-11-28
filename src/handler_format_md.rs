//! `:fmt` in a Markdown file — align pipe tables.
//!
//! `:fmt` formats the table under the cursor, `:fmt all` every table in
//! the file, and `:'<,'>fmt` (a visual selection) every table touching the
//! lines. The edits are one undo step and the cursor stays on the same
//! character of the same cell. The editor sends `md-fmt <args>` for `:fmt`
//! in Markdown files; other files keep using the language server.

use serde_json::{json, Value};
use txv_core::message::Message;
use txv_core::program::CommandContext;
use txv_core::view::EventSink;

use crate::commands::{CM_GOTO_LINE, CM_LSP_FORMAT_RESULT};
use crate::handler::{with_active_editor, AppState};
use crate::lsp::protocol::language_id;
use crate::md_table::{MdFormat, Scope};

/// The focused editor's text and cursor, and whether it is Markdown.
struct Target {
    text: String,
    markdown: bool,
    cursor: (usize, usize),
}

/// What `:fmt` was asked to format: "" (the table at the cursor), "all",
/// or "FIRST-LAST" (1-based lines).
fn parse_scope(arg: &str, cursor_line: usize) -> Result<Scope, String> {
    match arg.trim() {
        "" => Ok(Scope::At(cursor_line)),
        "all" => Ok(Scope::All),
        range => {
            let bad = || format!("Unknown argument '{range}' (use :fmt, :fmt all, or a line range)");
            let (first, last) = range.split_once('-').ok_or_else(bad)?;
            let first: usize = first.parse().map_err(|_| bad())?;
            let last: usize = last.parse().map_err(|_| bad())?;
            Ok(Scope::Lines(first.saturating_sub(1), last.saturating_sub(1)))
        }
    }
}

pub(crate) fn cmd_fmt(ctx: &mut CommandContext, _state: &mut AppState, arg: &str) {
    let mut target = None;
    with_active_editor(ctx, |ed| {
        target = Some(Target {
            text: ed.content(),
            markdown: language_id(ed.path()) == "markdown",
            cursor: (ed.editor().cursor_line(), ed.editor().cursor_col()),
        });
    });
    let sink = ctx.sink().clone();
    let Some(target) = target else {
        status(&sink, Message::warn("fmt", "No editor to format"));
        return;
    };
    if !target.markdown {
        status(
            &sink,
            Message::warn("fmt", "md-fmt aligns tables in Markdown files only"),
        );
        return;
    }
    let scope = match parse_scope(arg, target.cursor.0) {
        Ok(scope) => scope,
        Err(e) => {
            status(&sink, Message::warn("fmt", e));
            return;
        }
    };
    let fmt = MdFormat::of(&target.text, scope, target.cursor);
    apply(&sink, &fmt);
    status(&sink, report(&fmt, scope));
}

/// Replace the changed lines (one undo step), then put the cursor back.
fn apply(sink: &EventSink, fmt: &MdFormat) {
    if !fmt.edits().is_empty() {
        let edits: Vec<Value> = fmt
            .edits()
            .iter()
            .map(|(line, old_chars, text)| {
                json!({
                    "range": {
                        "start": {"line": line, "character": 0},
                        "end": {"line": line, "character": old_chars}
                    },
                    "newText": text
                })
            })
            .collect();
        sink.push_command(CM_LSP_FORMAT_RESULT, Some(Box::new(Value::Array(edits))));
    }
    if let Some((line, col)) = fmt.cursor() {
        sink.push_command(CM_GOTO_LINE, Some(Box::new((line as u32, col as u32))));
    }
}

fn report(fmt: &MdFormat, scope: Scope) -> Message {
    if fmt.tables() == 0 {
        let why = match scope {
            Scope::At(_) => "The cursor is not in a table",
            Scope::Lines(..) => "No tables in the selected lines",
            Scope::All => "No tables in this file",
        };
        return Message::warn("fmt", why);
    }
    if !fmt.widened().is_empty() {
        let lines: Vec<String> = fmt.widened().iter().map(|l| (l + 1).to_string()).collect();
        return Message::warn(
            "fmt",
            format!("Rows with extra cells widened the table: line {}", lines.join(", ")),
        );
    }
    let tables = if fmt.tables() == 1 {
        "1 table".to_string()
    } else {
        format!("{} tables", fmt.tables())
    };
    Message::info("fmt", format!("Formatted {tables}"))
}

fn status(sink: &EventSink, msg: Message) {
    sink.push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
}
