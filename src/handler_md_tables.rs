//! `:md-tables [raw|rendered]` — show this tab's Markdown tables as plain
//! text or drawn with frames. Without an argument it switches. The default
//! for new tabs is the `md.tables` setting.

use txv_core::message::Message;
use txv_core::program::CommandContext;

use crate::handler::{with_active_editor, AppState};

const ONLY_MARKDOWN: &str = "md-tables works on Markdown files only";

pub(crate) fn cmd_md_tables(ctx: &mut CommandContext, _state: &mut AppState, arg: &str) {
    let mut result: Option<Result<bool, String>> = None;
    with_active_editor(ctx, |ed| {
        if !ed.delegate().is_markdown() {
            result = Some(Err(ONLY_MARKDOWN.to_string()));
            return;
        }
        let rendered = match arg.trim() {
            "" => !ed.delegate().md_tables().rendered(),
            "rendered" => true,
            "raw" => false,
            other => {
                result = Some(Err(format!(
                    "Unknown argument '{other}' (use raw, rendered, or nothing)"
                )));
                return;
            }
        };
        ed.delegate_mut().md_tables_mut().set_rendered(rendered);
        ed.ensure_cursor_visible();
        ed.mark_dirty();
        result = Some(Ok(rendered));
    });
    let msg = match result {
        Some(Ok(true)) => Message::info("md", "Tables are drawn with frames"),
        Some(Ok(false)) => Message::info("md", "Tables are shown as plain text"),
        Some(Err(e)) => Message::warn("md", e),
        None => Message::warn("md", ONLY_MARKDOWN),
    };
    ctx.sink()
        .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
}
