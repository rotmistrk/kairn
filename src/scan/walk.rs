//! Walking a root within its scan limits (repository discovery, grep, the
//! file and symbol finders).

use std::path::Path;

use ignore::WalkBuilder;

use super::effective::Effective;

/// Makes `builder` skip whatever is in the root's `ignore` list.
pub fn skip_ignored<'a>(builder: &'a mut WalkBuilder, root: &Path, limits: &Effective) -> &'a mut WalkBuilder {
    let (base, limits) = (root.to_path_buf(), limits.clone());
    builder.filter_entry(move |e| !is_ignored_below(&base, e.path(), &limits))
}

/// True when `path` below `root` is in the root's `ignore` list.
pub fn is_ignored_below(root: &Path, path: &Path, limits: &Effective) -> bool {
    path.strip_prefix(root)
        .ok()
        .is_some_and(|rel| limits.is_ignored(&rel.to_string_lossy()))
}
