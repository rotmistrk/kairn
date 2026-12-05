//! A view's action table: (name, help, run), the one list a `KeyBound`
//! view gets its `actions()` and its `run_action` from.

use txv_core::keymap::ActionMeta;
use txv_core::prelude::HandleResult;

/// One action of a view class `V`.
pub type ViewAction<V> = (&'static str, &'static str, fn(&mut V));

/// The table as `ActionMeta`s (for `KeyBound::actions`).
pub fn action_metas<V>(table: &[ViewAction<V>]) -> Vec<ActionMeta> {
    table
        .iter()
        .map(|(name, help, _)| ActionMeta::new(*name, *help))
        .collect()
}

/// Run `name` from `table`: `Consumed`, or `Ignored` when it is not there.
pub fn run_view_action<V>(table: &[ViewAction<V>], view: &mut V, name: &str) -> HandleResult {
    match table.iter().find(|(n, _, _)| *n == name) {
        Some((_, _, run)) => {
            run(view);
            HandleResult::Consumed
        }
        None => HandleResult::Ignored,
    }
}
