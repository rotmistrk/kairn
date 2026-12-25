//! Which tab name an `M-x kiro` / `M-x claude` starts: the one given, the one
//! of the session being resumed, or the smallest free number.

use txv_core::message::Message;
use txv_core::prelude::EventSink;
use txv_widgets::tiled_workspace::TiledWorkspace;
use txv_widgets::TabLabel;

use crate::agent_kind::AgentKind;
use crate::desktop::{focus_tab, tab_key, SlotId};
use crate::handler::AppState;
use crate::kiro_launch::LaunchArgs;

/// The tab name to start: the one given (cleaned up), else `preferred` (the
/// name of the session being resumed), else the smallest free number. `None`
/// when that tab is open: it was focused instead.
pub(crate) fn claim_name(
    desktop: &mut TiledWorkspace,
    state: &mut AppState,
    sink: &EventSink,
    kind: AgentKind,
    launch: &LaunchArgs,
    preferred: Option<String>,
) -> Option<String> {
    let source = kind.source();
    if let Some(n) = launch.name().filter(|n| n.changed()) {
        report(sink, Message::info(source, format!("tab name: {}", n.as_str())));
    }
    let name = match launch.name() {
        Some(n) => n.as_str().to_string(),
        None => preferred.unwrap_or_else(|| state.registry(kind).next_number()),
    };
    let label = state.registry(kind).label_of_name(&name);
    if state.registry(kind).contains(&label) {
        if tab_exists(desktop, &label) {
            focus_open(desktop, sink, kind, &label, launch.fresh());
            return None;
        }
        // Open in the registry, no tab: its insert was cancelled (eviction prompt).
        let keep = state.settings().kiro().history();
        state.registry_mut(kind).close(&label, keep);
    }
    Some(name)
}

/// `M-x kiro --name X` for an open X: go to it (`--new` cannot restart it).
fn focus_open(desktop: &mut TiledWorkspace, sink: &EventSink, kind: AgentKind, label: &TabLabel, fresh: bool) {
    let title = tab_key(label);
    if fresh {
        let text = format!("{title} is open: close it to start it fresh");
        return report(sink, Message::error(kind.source(), text));
    }
    focus_tab(desktop, SlotId::Tools, label);
    report(sink, Message::info(kind.source(), format!("{title} is already open")));
}

fn tab_exists(desktop: &TiledWorkspace, label: &TabLabel) -> bool {
    desktop
        .panel(SlotId::Tools as usize)
        .is_some_and(|p| p.find_tab(label).is_some())
}

/// Put `message` in the status bar and message ring.
pub(crate) fn report(sink: &EventSink, message: Message) {
    sink.push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(message)));
}
