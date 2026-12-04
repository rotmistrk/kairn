//! The status bar mode of a focused terminal tab in scroll mode.

use txv_widgets::tiled_workspace::TiledWorkspace;
use txv_widgets::PtyTerminal;

use crate::desktop::SlotId;

/// `SCROLL n/m` (n lines back of m kept) when the active tab of `slot` is
/// a terminal in scroll mode.
pub(crate) fn terminal_scroll_mode(desktop: &mut TiledWorkspace, slot: SlotId) -> Option<String> {
    let term = desktop
        .panel_mut(slot as usize)
        .and_then(|p| p.active_view_mut())
        .and_then(|v| v.as_any_mut())
        .and_then(|a| a.downcast_ref::<PtyTerminal>())
        .filter(|t| t.in_scroll_mode())?;
    let (back, kept) = term.scroll_position();
    Some(format!("SCROLL {back}/{kept}"))
}
