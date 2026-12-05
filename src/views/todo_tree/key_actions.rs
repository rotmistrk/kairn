//! The actions of class `todo` and their default keys.

use std::any::Any;

use txv_core::event::CommandId;
use txv_core::keymap::{ActionMeta, KeyBound};
use txv_core::prelude::*;
use txv_widgets::tree_view::TreeData;

use super::handle::{self, DataOp, HandleAction};
use super::TodoTreeView;
use crate::commands::*;
use crate::keymap::{action_metas, run_view_action, ClassKeys, KeyDispatch, ViewAction};

const ACTIONS: &[ViewAction<TodoTreeView>] = &[
    ("down", "Move down an item", |v| {
        v.table_key(KeyCode::Down, KeyMod::NONE)
    }),
    ("up", "Move up an item", |v| v.table_key(KeyCode::Up, KeyMod::NONE)),
    ("page-down", "Move down a page", |v| {
        v.table_key(KeyCode::PageDown, KeyMod::NONE)
    }),
    ("page-up", "Move up a page", |v| {
        v.table_key(KeyCode::PageUp, KeyMod::NONE)
    }),
    ("top", "Go to the first item", |v| {
        v.table_key(KeyCode::Home, KeyMod::NONE)
    }),
    ("bottom", "Go to the last item", |v| {
        v.table_key(KeyCode::End, KeyMod::NONE)
    }),
    ("collapse", "Collapse the item, or go to its parent", |v| {
        v.table_key(KeyCode::Left, KeyMod::NONE)
    }),
    ("expand", "Expand or collapse the item", |v| {
        v.table_key(KeyCode::Char('l'), KeyMod::NONE)
    }),
    ("next-column", "Switch the focused column", |v| {
        v.table_key(KeyCode::Tab, KeyMod::NONE)
    }),
    ("undo", "Undo the last change", |v| {
        v.table_key(KeyCode::Char('u'), KeyMod::NONE)
    }),
    ("redo", "Redo the last undone change", |v| {
        v.table_key(KeyCode::Char('r'), KeyMod::CTRL)
    }),
    ("toggle-complete", "Mark the item done or not done", |v| {
        v.data_op(handle::toggle_complete)
    }),
    ("priority-5", "Mark the item important (priority 5)", |v| {
        v.data_op(handle::set_priority_5)
    }),
    ("new-sibling", "New item after this one", TodoTreeView::new_sibling),
    ("new-child", "New child item", |v| v.data_op(handle::new_child)),
    ("delete", "Delete the item (asks first)", |v| v.data_op(handle::delete)),
    ("sort", "Sort the children", |v| v.data_op(handle::sort)),
    ("clone", "Duplicate the item", |v| v.data_op(handle::clone)),
    ("copy", "Copy the item", |v| v.data_op(handle::copy)),
    ("paste", "Paste the copied item after this one", |v| {
        v.data_op(handle::paste)
    }),
    ("swap-down", "Move the item down", |v| v.data_op(handle::swap_down)),
    ("swap-up", "Move the item up", |v| v.data_op(handle::swap_up)),
    ("promote", "Move the item out of its parent", |v| {
        v.data_op(handle::promote)
    }),
    ("demote", "Move the item into the one above", |v| {
        v.data_op(handle::demote)
    }),
    ("filter", "Filter the items by typing", |v| {
        v.data_op(|_, _, _| Some(HandleAction::EnterFilter))
    }),
    ("encrypt", "Encrypt or decrypt the item's note", |v| {
        v.data_op(handle::crypto)
    }),
    ("open-note", "Open the item's note", |v| v.data_op(handle::open_note)),
    ("expand-or-note", "Expand the item, or open its note", |v| {
        v.data_op(handle::right_expand_or_note)
    }),
    ("open-note-focus", "Open the note and focus it", |v| {
        v.data_op(handle::open_note_focus)
    }),
    ("edit", "Edit the item's title", TodoTreeView::edit_title),
    ("progress", "Start or stop work on the item", |v| {
        v.status_op(CM_TODO_TOGGLE_PROGRESS)
    }),
    ("pause", "Pause or resume the item", |v| {
        v.status_op(CM_TODO_TOGGLE_PAUSE)
    }),
    ("priority-up", "Raise the priority", |v| {
        v.status_op(CM_TODO_PRIORITY_UP)
    }),
    ("priority-down", "Lower the priority", |v| {
        v.status_op(CM_TODO_PRIORITY_DOWN)
    }),
    ("loe-up", "Raise the level of effort", |v| v.status_op(CM_TODO_LOE_UP)),
    ("loe-down", "Lower the level of effort", |v| {
        v.status_op(CM_TODO_LOE_DOWN)
    }),
];

/// Esc clears a filter; with none it is left to the parent.
const CLEAR_FILTER: (&str, &str) = ("clear-filter", "Clear the filter");

const DEFAULT_KEYS: &[(&str, &str)] = &[
    ("j", "down"),
    ("Down", "down"),
    ("k", "up"),
    ("Up", "up"),
    ("PageDown", "page-down"),
    ("PageUp", "page-up"),
    ("g", "top"),
    ("Home", "top"),
    ("G", "bottom"),
    ("End", "bottom"),
    ("h", "collapse"),
    ("Left", "collapse"),
    ("l", "expand"),
    ("Tab", "next-column"),
    ("u", "undo"),
    ("C-r", "redo"),
    ("Space", "toggle-complete"),
    ("!", "priority-5"),
    ("n", "new-sibling"),
    ("b", "new-child"),
    ("d", "delete"),
    ("S", "sort"),
    ("c", "clone"),
    ("y", "copy"),
    ("C-c", "copy"),
    ("p", "paste"),
    ("C-v", "paste"),
    ("J", "swap-down"),
    ("S-Down", "swap-down"),
    ("K", "swap-up"),
    ("S-Up", "swap-up"),
    ("H", "promote"),
    ("S-Left", "promote"),
    ("L", "demote"),
    ("S-Right", "demote"),
    ("/", "filter"),
    ("C-l", "encrypt"),
    ("Enter", "open-note"),
    ("Right", "expand-or-note"),
    ("N", "open-note-focus"),
    ("e", "edit"),
    ("i", "progress"),
    ("\\", "pause"),
    ("+", "priority-up"),
    ("=", "priority-up"),
    ("-", "priority-down"),
    (">", "loe-up"),
    ("<", "loe-down"),
    ("Esc", "clear-filter"),
];

impl KeyBound for TodoTreeView {
    fn binding_class() -> &'static str {
        "todo"
    }

    fn actions() -> Vec<ActionMeta> {
        let mut actions = action_metas(ACTIONS);
        actions.push(ActionMeta::new(CLEAR_FILTER.0, CLEAR_FILTER.1));
        actions
    }

    fn default_keys() -> &'static [(&'static str, &'static str)] {
        DEFAULT_KEYS
    }

    fn run_action(&mut self, action: &str) -> HandleResult {
        if action == CLEAR_FILTER.0 {
            return self.clear_filter_text();
        }
        run_view_action(ACTIONS, self, action)
    }
}

impl KeyDispatch for TodoTreeView {
    fn class_keys(&mut self) -> &mut ClassKeys {
        &mut self.keys
    }

    fn run_bound_action(&mut self, name: &str, _arg: Option<u16>) -> HandleResult {
        self.run_action(name)
    }

    fn put(&mut self, id: CommandId, data: Option<Box<dyn Any + Send>>) {
        self.group.put_command(id, data);
    }
}

impl TodoTreeView {
    /// The tree table's own handling of `code` (motions, columns, undo).
    fn table_key(&mut self, code: KeyCode, mods: KeyMod) {
        let prev = self.inner_mut().cursor();
        let result = self.inner_mut().handle(&Event::Key(KeyEvent::new(code, mods)));
        if result == HandleResult::Consumed {
            self.mark_tree_dirty();
        }
        self.emit_note_update_if_cursor_changed(prev);
    }

    /// Run `op` on the item under the cursor and apply what it asks for.
    fn data_op(&mut self, op: DataOp) {
        let cursor = self.inner_mut().cursor();
        if cursor >= self.inner_mut().data_mut().visible_count() {
            return;
        }
        let id = self.inner_mut().data_mut().visible_id(cursor);
        let Some(action) = op(self.inner_mut().data_mut(), id, cursor) else {
            return;
        };
        if matches!(action, HandleAction::ConfirmDelete) {
            self.group
                .put_command(CM_SET_CONFIRM_CONTEXT, Some(Box::new(ConfirmContext::TodoDelete)));
            let msg = "Delete item? [y]es [Esc]cancel".to_string();
            self.group.put_command(CM_CONFIRM, Some(Box::new(msg)));
        }
        self.apply_action(action);
        self.emit_note_update_if_cursor_changed(cursor);
    }

    fn status_op(&mut self, id: CommandId) {
        self.handle_status_command(id);
    }

    /// `n` on an empty list adds the first item.
    fn new_sibling(&mut self) {
        if self.inner_mut().data_mut().visible_count() == 0 {
            self.inner_mut().data_mut().add_first_item();
        } else {
            self.data_op(handle::new_sibling);
        }
    }

    fn edit_title(&mut self) {
        if self.inner_mut().data_mut().visible_count() > 0 {
            self.start_edit();
        }
    }

    fn clear_filter_text(&mut self) -> HandleResult {
        if self.inner_mut().data_mut().filter_text().is_empty() {
            return HandleResult::Ignored;
        }
        self.inner_mut().data_mut().clear_filter_text();
        self.inner_mut().data_mut().rebuild_flat();
        self.inner_mut().set_cursor(0);
        self.mark_tree_dirty();
        HandleResult::Consumed
    }
}
