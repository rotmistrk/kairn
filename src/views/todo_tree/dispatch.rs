//! TodoTreeView key dispatch — normal mode.

use txv_core::prelude::*;
use txv_widgets::CM_ACTIVATE_GROUP;

use super::{TodoTreeView, TODO_STATUS_GROUP};
use crate::keymap::KeyDispatch;

impl TodoTreeView {
    /// Keys go only through the live `todo` bindings (`key_actions.rs`).
    pub(super) fn handle_normal_key(&mut self, key: &KeyEvent) -> HandleResult {
        self.dispatch_key(*key)
    }

    pub(super) fn drain_edit_commands(&mut self) {
        for ev in self.child_sink.drain() {
            if let Event::Command { id, data, .. } = ev {
                match id {
                    CM_OK => {
                        let text = data
                            .and_then(|d| d.downcast::<String>().ok())
                            .map(|s| *s)
                            .unwrap_or_default();
                        let row = self.editing_row.take().unwrap_or(0);
                        self.remove_input_line();
                        self.inner_mut().data_mut().update_title(row, text);
                        self.mark_tree_dirty();
                        self.group
                            .put_command(CM_ACTIVATE_GROUP, Some(Box::new(TODO_STATUS_GROUP)));
                        return;
                    }
                    CM_CANCEL => {
                        self.cancel_edit();
                        return;
                    }
                    _ => {
                        self.group.put_command(id, data);
                    }
                }
            }
        }
    }

    pub(super) fn drain_child_sink(&mut self) {
        self.child_sink.drain();
    }

    pub(super) fn handle_filter_key(&mut self, key: &KeyEvent, event: &Event) -> HandleResult {
        let result = self.group.dispatch(event);
        self.drain_child_sink();
        let text = self.input_line_mut().map(|input| input.text().to_string());
        if let Some(text) = text {
            self.inner_mut().data_mut().set_filter_text(text);
        }
        self.inner_mut().data_mut().rebuild_flat();
        self.inner_mut().set_cursor(0);
        self.mark_tree_dirty();
        if key.code() == KeyCode::Esc {
            self.cancel_filter();
        } else if key.code() == KeyCode::Enter {
            self.commit_filter();
        }
        if result == HandleResult::Consumed {
            result
        } else {
            HandleResult::Consumed
        }
    }
}
