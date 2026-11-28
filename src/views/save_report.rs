//! The status message after a table or tree view saves its file.

use std::path::Path;

use txv_core::message::Message;

/// "Saved: name" or "Save failed: error", from `source` ("csv", "struct").
pub(crate) fn save_report(source: &'static str, path: &Path, result: &Result<(), String>) -> Message {
    match result {
        Ok(()) => {
            let name = path
                .file_name()
                .map(|f| f.to_string_lossy().to_string())
                .unwrap_or_default();
            Message::info(source, format!("Saved: {name}"))
        }
        Err(e) => Message::error(source, format!("Save failed: {e}")),
    }
}
