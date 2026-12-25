//! Handler logic for tab eviction — LRU close via ConfirmItem prompt.

use txv_core::message::Message;
use txv_core::prelude::*;

use crate::app_state::AppState;
use crate::commands::{ConfirmContext, CM_CONFIRM, CM_SET_CONFIRM_CONTEXT};
use crate::desktop::{tab_key, SlotId};
use crate::eviction::PendingTab;
use crate::handler_close::{closed_tab_at, on_tab_removed};
use crate::settings::KiroEvict;
use crate::views::editor::{EditorView, EditorViewExt};
use txv_widgets::tiled_workspace::TiledWorkspace;
use txv_widgets::TabLabel;

/// Try to insert a tab, handling eviction if at capacity.
/// Returns true if the tab was inserted immediately.
/// Returns false if the LRU tab's close prompt was triggered (pending).
pub fn try_insert_tab(
    desktop: &mut TiledWorkspace,
    state: &mut AppState,
    sink: &EventSink,
    slot: SlotId,
    label: TabLabel,
    view: Box<dyn View>,
) -> bool {
    state.pending_mut().set_pending_tab(None);

    let max = state.settings().max_tabs() as usize;
    let Some(panel) = desktop.panel(slot as usize) else {
        return false;
    };
    let count = panel.tab_count();
    if max == 0 || count < max {
        desktop.insert_tab(slot as usize, label, view);
        return true;
    }

    let lru_idx = match desktop.panel(slot as usize).and_then(|p| p.lru_index()) {
        Some(i) => i,
        None => {
            desktop.insert_tab(slot as usize, label, view);
            return true;
        }
    };

    if can_evict_lru(desktop, state, slot, lru_idx) {
        evict_and_insert(desktop, state, slot, lru_idx, label, view);
        return true;
    }

    if let Some(panel) = desktop.panel_mut(slot as usize) {
        panel.set_active(lru_idx);
    }
    trigger_close_prompt(desktop, sink, slot, lru_idx);
    state
        .pending_mut()
        .set_pending_tab(Some(PendingTab { slot, label, view }));
    false
}

fn can_evict_lru(desktop: &mut TiledWorkspace, state: &AppState, slot: SlotId, lru_idx: usize) -> bool {
    let Some(panel) = desktop.panel(slot as usize) else {
        return false;
    };
    if panel.can_close_tab(lru_idx) == CloseResult::Ok {
        return true;
    }
    // A Kiro tab can be reopened by name, so `kiro.evict close` closes it without asking.
    state.settings().kiro().evict() == KiroEvict::Close
        && panel
            .tab_label(lru_idx)
            .is_some_and(|l| state.kiro_registry().contains(l) || state.claude_registry().contains(l))
}

fn evict_and_insert(
    desktop: &mut TiledWorkspace,
    state: &mut AppState,
    slot: SlotId,
    lru_idx: usize,
    label: TabLabel,
    view: Box<dyn View>,
) {
    if state.settings().editor_defaults().autosave() {
        autosave_tab(desktop, slot, lru_idx);
    }
    if let Some(panel) = desktop.panel_mut(slot as usize) {
        let closed = closed_tab_at(panel, lru_idx);
        panel.remove_tab(lru_idx);
        on_tab_removed(state, &closed);
    }
    desktop.insert_tab(slot as usize, label, view);
}

fn autosave_tab(desktop: &mut TiledWorkspace, slot: SlotId, idx: usize) {
    let editor = desktop
        .panel_mut(slot as usize)
        .and_then(|p| p.view_at_mut(idx))
        .and_then(|v| v.as_any_mut())
        .and_then(|a| a.downcast_mut::<EditorView>());
    if let Some(editor) = editor {
        if editor.editor().buf().is_dirty() {
            let _ = editor.save();
        }
    }
}

fn trigger_close_prompt(desktop: &mut TiledWorkspace, sink: &EventSink, slot: SlotId, idx: usize) {
    let Some(panel) = desktop.panel_mut(slot as usize) else {
        return;
    };
    let label = panel.tab_label(idx).cloned().unwrap_or_else(|| TabLabel::new(""));
    let title = tab_key(&label);
    let Some(view) = panel.view_at_mut(idx) else {
        return;
    };
    match view.as_any_mut().and_then(|a| a.downcast_mut::<EditorView>()) {
        Some(editor) => {
            editor.request_close();
            let path = editor.path().to_string_lossy().to_string();
            ask(
                sink,
                ConfirmContext::EditorClose(path),
                "Save changes? [y]es [n]o [Esc]cancel",
            );
        }
        // Anything else that refuses to close is still running (a terminal).
        None => {
            let question = format!("Panel full: close {title} (still running)? [y]es [n]o");
            ask(sink, ConfirmContext::EvictTab(label), &question);
        }
    }
}

fn ask(sink: &EventSink, context: ConfirmContext, question: &str) {
    sink.push_command(CM_SET_CONFIRM_CONTEXT, Some(Box::new(context)));
    sink.push_command(CM_CONFIRM, Some(Box::new(question.to_string())));
}

/// The user declined closing the oldest tab: the queued tab is not opened.
pub fn drop_pending_insert(state: &mut AppState, sink: &EventSink) {
    if let Some(pending) = state.pending_mut().take_pending_tab() {
        let text = format!("{} not opened: the panel is full (tabs.max)", tab_key(&pending.label));
        sink.push_command(
            txv_widgets::CM_STATUS_MESSAGE,
            Some(Box::new(Message::warn("tabs", text))),
        );
    }
}

/// Remove the tab the user just confirmed closing (it was made active by
/// `try_insert_tab`) and insert the pending tab in its place.
pub fn complete_pending_insert(desktop: &mut TiledWorkspace, state: &mut AppState) {
    let Some(pending) = state.pending_mut().take_pending_tab() else {
        return;
    };
    let slot = pending.slot;
    if let Some(panel) = desktop.panel_mut(slot as usize) {
        let active = panel.active_index();
        let closed = closed_tab_at(panel, active);
        panel.remove_tab(active);
        on_tab_removed(state, &closed);
    }
    desktop.insert_tab(slot as usize, pending.label, pending.view);
}
