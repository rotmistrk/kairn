//! `:select QUERY` and `:noselect` — query the CSV/TSV table in view.
//!
//! The query text reaches the parser as typed: these commands are
//! dispatched before any Tcl evaluation, so `$name` stays a column.

use txv_core::message::Message;
use txv_core::program::CommandContext;

use crate::handler::{downcast_desktop, AppState};
use crate::views::csv_view::CsvView;

const NOT_CSV: &str = "select works on CSV/TSV tables";

pub(crate) fn cmd_select(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    let query = arg.trim();
    // The command line reads "select <arg>": the query starts after both.
    let command_offset = "select ".len() + (arg.len() - arg.trim_start().len());
    let result = with_csv(ctx, |csv| {
        if query.is_empty() || query == "*" {
            return Ok(restore(csv));
        }
        csv.run_select(query, command_offset)
    });
    state.ui_mut().set_tab_titles_dirty(true);
    report(ctx, "select", result);
}

pub(crate) fn cmd_noselect(ctx: &mut CommandContext, state: &mut AppState, _arg: &str) {
    let result = with_csv(ctx, |csv| Ok(restore(csv)));
    state.ui_mut().set_tab_titles_dirty(true);
    report(ctx, "select", result);
}

fn restore(csv: &mut CsvView) -> String {
    if csv.end_select() {
        "Showing the whole table".to_string()
    } else {
        "No query result to leave".to_string()
    }
}

/// The CSV view in the focused panel, if that is what is shown there.
pub(crate) fn focused_csv<'a>(ctx: &'a mut CommandContext) -> Option<&'a mut CsvView> {
    let desktop = downcast_desktop(ctx.desktop_mut())?;
    let slot = desktop.focused_panel();
    desktop
        .panel_mut(slot)
        .and_then(|p| p.active_view_mut())
        .and_then(|v| v.as_any_mut())
        .and_then(|a| a.downcast_mut::<CsvView>())
}

/// Run `f` on the focused panel's CSV view.
fn with_csv(
    ctx: &mut CommandContext,
    f: impl FnOnce(&mut CsvView) -> Result<String, String>,
) -> Result<String, String> {
    f(focused_csv(ctx).ok_or(NOT_CSV)?)
}

pub(crate) fn report(ctx: &mut CommandContext, origin: &'static str, result: Result<String, String>) {
    let msg = match result {
        Ok(text) => Message::info(origin, text),
        Err(e) => Message::error(origin, e),
    };
    ctx.sink()
        .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
}
