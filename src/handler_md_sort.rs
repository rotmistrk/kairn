//! `:md-sort [COLUMN] [asc|desc]` — sort the Markdown table under the
//! cursor by a column (default: the cursor's column), keeping equal rows
//! in their order.

use txv_core::message::Message;
use txv_core::program::CommandContext;

use crate::handler::{with_active_editor, AppState};
use crate::views::editor::md_table_sort::sort_table;

pub(crate) fn cmd_md_sort(ctx: &mut CommandContext, _state: &mut AppState, arg: &str) {
    let mut result = None;
    with_active_editor(ctx, |ed| result = Some(sort_table(ed, arg)));
    let msg = match result {
        Some(Ok(done)) => Message::info("md-sort", done),
        Some(Err(e)) => Message::warn("md-sort", e),
        None => Message::warn("md-sort", "No editor to sort in"),
    };
    ctx.sink()
        .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
}
