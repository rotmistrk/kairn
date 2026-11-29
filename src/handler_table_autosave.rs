//! Autosave of CSV tables and JSON trees (`csv.autosave`, `json.autosave`).
//!
//! On every tick, each center tab with unsaved changes is written once it
//! has been unsaved for the setting's delay. A failed write is reported
//! once, in the status bar and the message ring, and retried after another
//! delay. A `:select` result on screen holds the write back until the
//! table is shown again.

use std::path::Path;
use std::time::Instant;

use txv_core::message::Message;
use txv_core::program::CommandContext;
use txv_core::view::View;
use txv_widgets::tab_panel::TabPanel;

use crate::app_state::AppState;
use crate::autosave_settings::AutosaveSettings;
use crate::handler::downcast_desktop;
use crate::open_files::{has_unsaved_changes, view_file};
use crate::settings::AppSettings;
use crate::slots::SlotId;
use crate::tab_save::save_document;
use crate::views::csv_view::CsvView;
use crate::views::struct_view::StructuredView;

/// The autosave setting that applies to `view`, if it is a table or tree.
pub(crate) fn autosave_for(view: &mut dyn View, settings: &AppSettings) -> Option<AutosaveSettings> {
    let any = view.as_any_mut()?;
    if any.downcast_ref::<CsvView>().is_some() {
        return Some(settings.csv_autosave());
    }
    any.downcast_ref::<StructuredView>().map(|_| settings.json_autosave())
}

/// Write the tabs that have been unsaved for long enough.
pub(crate) fn autosave_tables(ctx: &mut CommandContext, state: &mut AppState) {
    let (csv, json) = (state.settings().csv_autosave(), state.settings().json_autosave());
    if !csv.enabled() && !json.enabled() {
        return;
    }
    let now = Instant::now();
    let settings = state.settings().clone();
    let mut failures = Vec::new();
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let Some(sp) = desktop.split_panel_mut(SlotId::Center as usize) else {
        return;
    };
    for child in 0..sp.child_count() {
        let panel = sp
            .child_mut(child)
            .and_then(|c| c.as_any_mut())
            .and_then(|a| a.downcast_mut::<TabPanel>());
        if let Some(panel) = panel {
            autosave_panel(panel, &settings, state, now, &mut failures);
        }
    }
    for message in failures {
        let msg = Message::error("autosave", message);
        ctx.sink()
            .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
    }
}

fn autosave_panel(
    panel: &mut TabPanel,
    settings: &AppSettings,
    state: &mut AppState,
    now: Instant,
    failures: &mut Vec<String>,
) {
    for i in 0..panel.tab_count() {
        let Some(view) = panel.view_at_mut(i) else {
            continue;
        };
        let Some(auto) = autosave_for(view, settings).filter(AutosaveSettings::enabled) else {
            continue;
        };
        let Some(file) = view_file(view) else {
            continue;
        };
        let showing_result = view
            .as_any_mut()
            .and_then(|a| a.downcast_ref::<CsvView>())
            .is_some_and(CsvView::in_query);
        let unsaved = has_unsaved_changes(view) && !showing_result;
        let clock = state.table_autosave_mut();
        if !clock.is_due(&file, unsaved, now, auto.delay()) {
            continue;
        }
        match save_document(view) {
            Some(Err(e)) => {
                log::error!("autosave of {}: {e}", file.display());
                if clock.failed(&file, now) {
                    failures.push(format!("Could not save {}: {e}", short_name(&file)));
                }
            }
            _ => clock.saved(&file),
        }
    }
}

/// The file's name without its directories, for a status line.
fn short_name(file: &Path) -> String {
    file.file_name()
        .map_or_else(|| file.display().to_string(), |n| n.to_string_lossy().to_string())
}
