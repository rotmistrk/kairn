//! `remove-root` completion: the workspace roots.

use txv_core::complete::CompletionVisitor;

use super::{Entry, RootsList};

/// Workspace roots containing `partial`.
pub(super) fn complete_roots(
    partial: &str,
    roots: &RootsList,
    visitor: &mut CompletionVisitor<'_>,
) -> Result<(), Box<dyn std::error::Error>> {
    let roots = roots.lock().unwrap_or_else(|e| e.into_inner());
    for r in roots.iter().filter(|r| r.contains(partial)) {
        let e = Entry {
            text: format!("remove-root {r}"),
            display: r.clone(),
            kind: "path",
        };
        if !visitor(&e)? {
            break;
        }
    }
    Ok(())
}
