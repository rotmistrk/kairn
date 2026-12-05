//! Key handling for StructuredView — navigation and editing dispatch.

pub(crate) mod clipboard_ops;
pub(crate) mod filter_ops;
pub(crate) mod move_ops;
pub(crate) mod ops;

use txv_core::message::Message;
use txv_core::prelude::*;

use crate::structured::NodeKind;
use crate::views::save_report::save_report;

use super::{ColFocus, EditTarget, StructuredView};

/// Handle CM_SAVE (`:w`) for the structured view.
pub fn handle_save_command(view: &mut StructuredView) -> HandleResult {
    let result = view.save();
    let msg = save_report("struct", &view.path, &result);
    view.group
        .put_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
    HandleResult::Consumed
}

pub fn drain_edit_commands(view: &mut StructuredView) {
    for ev in view.child_sink.drain() {
        if let Event::Command { id, data, .. } = ev {
            match id {
                CM_OK => {
                    let text = data
                        .and_then(|d| d.downcast::<String>().ok())
                        .map(|s| *s)
                        .unwrap_or_default();
                    handle_commit(view, text);
                    return;
                }
                CM_CANCEL => {
                    view.filtering = false;
                    view.sort_path_target = None;
                    view.cancel_edit();
                    return;
                }
                _ => {}
            }
        }
    }
}

fn handle_commit(view: &mut StructuredView, text: String) {
    if view.filtering {
        view.remove_input_child();
        view.editing_row = None;
        view.inner_mut().data_mut().set_filter_text(text);
        view.filtering = false;
        view.rebuild_visible();
        view.clamp_cursor();
        view.sync_title();
    } else if let Some(sort_target) = view.sort_path_target.take() {
        view.remove_input_child();
        view.editing_row = None;
        view.save_undo_point();
        view.inner_mut()
            .data_mut()
            .doc_mut()
            .sort_children_by_path(sort_target, &text, true);
        view.dirty = true;
        view.sync_title();
        view.rebuild_visible();
    } else {
        view.save_undo_point();
        if let Some(err) = view.commit_edit() {
            let msg = Message::error("struct", err);
            view.group
                .put_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
        }
    }
    view.group.mark_dirty();
}

pub(crate) fn jump_top(view: &mut StructuredView) {
    view.inner_mut().set_cursor(0);
}

pub(crate) fn jump_bottom(view: &mut StructuredView) {
    let max = view.inner_mut().data_mut().visible_nodes().len().saturating_sub(1);
    view.inner_mut().set_cursor(max);
}

pub(crate) fn move_down(view: &mut StructuredView) {
    let max = view.inner_mut().data_mut().visible_nodes().len().saturating_sub(1);
    let cur = view.inner().cursor();
    if cur < max {
        view.inner_mut().set_cursor(cur + 1);
    }
}

pub(crate) fn move_up(view: &mut StructuredView) {
    let cur = view.inner().cursor();
    if cur > 0 {
        view.inner_mut().set_cursor(cur - 1);
    }
}

pub(crate) fn expand(view: &mut StructuredView) {
    let cursor = view.inner().cursor();
    if let Some(&node_id) = view.inner_mut().data_mut().visible_nodes().get(cursor) {
        if view.inner_mut().data_mut().doc().node_kind(node_id) != NodeKind::Scalar {
            view.inner_mut().data_mut().doc_mut().toggle_expand(node_id);
            view.rebuild_visible();
            view.clamp_cursor();
            view.group.mark_dirty();
        }
    }
}

pub(crate) fn collapse_or_parent(view: &mut StructuredView) {
    let cursor = view.inner().cursor();
    if let Some(&node_id) = view.inner_mut().data_mut().visible_nodes().get(cursor) {
        let kind = view.inner_mut().data_mut().doc().node_kind(node_id);
        if kind != NodeKind::Scalar && view.inner_mut().data_mut().doc().is_expanded(node_id) {
            view.inner_mut().data_mut().doc_mut().toggle_expand(node_id);
            view.rebuild_visible();
            view.group.mark_dirty();
        } else if let Some(parent) = view.inner_mut().data_mut().doc().parent(node_id) {
            if let Some(pos) = view
                .inner_mut()
                .data_mut()
                .visible_nodes()
                .iter()
                .position(|&n| n == parent)
            {
                view.inner_mut().set_cursor(pos);
            }
        }
    }
}

pub(crate) fn tab_focus(view: &mut StructuredView) {
    view.col_focus = match view.col_focus {
        ColFocus::Key => ColFocus::Value,
        ColFocus::Value => ColFocus::Meta,
        ColFocus::Meta => ColFocus::Key,
    };
    let idx = view.col_focus.as_col_index();
    view.inner_mut().set_focused_col(Some(idx));
}

pub(crate) fn enter(view: &mut StructuredView) {
    let cursor = view.inner().cursor();
    let Some(&node_id) = view.inner_mut().data_mut().visible_nodes().get(cursor) else {
        return;
    };
    match view.col_focus {
        ColFocus::Value => {
            if view.inner_mut().data_mut().doc().node_kind(node_id) == NodeKind::Scalar {
                view.start_edit(EditTarget::Value);
            }
        }
        ColFocus::Key => {
            if view.inner_mut().data_mut().doc().key(node_id).is_some() {
                view.start_edit(EditTarget::Key);
            }
        }
        ColFocus::Meta => {
            view.start_edit(EditTarget::Meta);
        }
    }
}
