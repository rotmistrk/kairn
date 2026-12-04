//! `:w NAME` / `:w! NAME`: write the focused document to another file, as
//! vim does. A CSV table writes what it shows (see handler_csv_export); a
//! text editor writes its buffer. The tab keeps its own file and its
//! unsaved state.

use std::fs;
use std::path::{Path, PathBuf};

use txv_core::program::CommandContext;

use crate::app_state::AppState;
use crate::handler::with_active_editor;
use crate::handler_csv_export::export_if_csv;
use crate::handler_select::report;

/// Handle `:w ARG` when `ARG` names a file. False when it does not (the
/// caller saves the tab's own file as usual).
pub(crate) fn write_to_if_named(ctx: &mut CommandContext, state: &AppState, arg: &str, overwrite: bool) -> bool {
    let name = arg.trim();
    if name.is_empty() {
        return false;
    }
    if export_if_csv(ctx, state, name, overwrite) {
        return true;
    }
    let target = resolve(state.root_dir(), name);
    let mut result = None;
    with_active_editor(ctx, |ed| {
        result = Some(write_text(&ed.content(), &target, name, overwrite))
    });
    let Some(result) = result else {
        return false;
    };
    report(ctx, "write", result);
    true
}

/// Write `text` to `target`; `shown` is the name as typed, for messages.
fn write_text(text: &str, target: &Path, shown: &str, overwrite: bool) -> Result<String, String> {
    if target.exists() && !overwrite {
        return Err(format!("{shown} exists; :w! {shown} replaces it"));
    }
    fs::write(target, text).map_err(|e| format!("Could not write {shown}: {e}"))?;
    Ok(format!("Wrote {} lines to {shown}", text.lines().count()))
}

/// `name` relative to the project root unless it is absolute.
pub(crate) fn resolve(root: &Path, name: &str) -> PathBuf {
    let path = PathBuf::from(name);
    if path.is_absolute() {
        path
    } else {
        root.join(path)
    }
}
