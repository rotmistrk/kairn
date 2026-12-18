//! `:md-diagrams [raw|rendered|flip]` — show this tab's diagram blocks as
//! text or as pictures, or open the block under the cursor as text (and
//! draw it again). Without an argument it switches all of them. The default
//! for new tabs is the `md.diagrams` setting.

use txv_core::message::Message;
use txv_core::program::CommandContext;

use crate::handler::{with_active_editor, AppState};

const ONLY_MARKDOWN: &str = "md-diagrams works on Markdown files only";

pub(crate) fn cmd_md_diagrams(ctx: &mut CommandContext, _state: &mut AppState, arg: &str) {
    let mut result: Option<Result<String, String>> = None;
    with_active_editor(ctx, |ed| {
        if !ed.delegate().is_markdown() {
            result = Some(Err(ONLY_MARKDOWN.to_string()));
            return;
        }
        result = Some(run(ed, arg.trim()));
        ed.ensure_cursor_visible();
        ed.mark_dirty();
    });
    let msg = match result {
        Some(Ok(text)) => Message::info("md", text),
        Some(Err(e)) => Message::warn("md", e),
        None => Message::warn("md", ONLY_MARKDOWN),
    };
    ctx.sink()
        .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
}

fn run(ed: &mut crate::views::editor::EditorView, arg: &str) -> Result<String, String> {
    let rendered = match arg {
        "" => !ed.delegate().md_diagrams().rendered(),
        "rendered" => true,
        "raw" => false,
        "flip" => return flip(ed),
        other => {
            return Err(format!(
                "Unknown argument '{other}' (use raw, rendered, flip, or nothing)"
            ))
        }
    };
    ed.delegate_mut().md_diagrams_mut().set_rendered(rendered);
    Ok(if rendered {
        "Diagrams are drawn as pictures".to_string()
    } else {
        "Diagrams are shown as text".to_string()
    })
}

fn flip(ed: &mut crate::views::editor::EditorView) -> Result<String, String> {
    let line = ed.editor().cursor_line();
    let as_text = ed.delegate().md_diagrams().flip_at(ed.editor(), line)?;
    Ok(if as_text {
        "Diagram opened as text (move off it to draw it again)".to_string()
    } else {
        "Diagram drawn again".to_string()
    })
}
