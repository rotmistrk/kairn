//! Confirmation context enum.

use txv_widgets::TabLabel;

/// Context for which confirmation is active.
#[derive(Debug, Clone)]
pub enum ConfirmContext {
    EditorClose(String),
    FileReload(String),
    Quit,
    TodoDelete,
    TodoCrypto,
    CsvDeleteRow,
    McpToolConfirm,
    /// A full panel: close this running tab (its title) for the queued one?
    EvictTab(TabLabel),
}
