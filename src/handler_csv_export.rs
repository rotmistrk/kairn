//! `:w FILE` and `:w! FILE` on a CSV table: write what the view shows
//! (the whole table, or a `:select` result) to another file. The view's own
//! file and its unsaved state are not touched.

use std::path::{Path, PathBuf};

use txv_core::program::CommandContext;

use crate::app_state::AppState;
use crate::handler_select::{focused_csv, report};

/// Handle `:w ARG` when the focused view is a CSV table and `ARG` names a
/// file. False when it is not (the caller saves as usual).
pub(crate) fn export_if_csv(ctx: &mut CommandContext, state: &AppState, arg: &str, overwrite: bool) -> bool {
    let name = arg.trim();
    if name.is_empty() {
        return false;
    }
    let target = resolve(state.root_dir(), name);
    let Some(csv) = focused_csv(ctx) else {
        return false;
    };
    let result = csv.export_to(&target, name, overwrite);
    report(ctx, "write", result);
    true
}

/// `name` relative to the project root unless it is absolute.
fn resolve(root: &Path, name: &str) -> PathBuf {
    let path = PathBuf::from(name);
    if path.is_absolute() {
        path
    } else {
        root.join(path)
    }
}
