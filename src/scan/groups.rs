//! Built-in ignore groups (`@js`, `@python`, ...).

const GROUPS: &[(&str, &[&str])] = &[
    ("@vcs", &[".git", ".hg", ".svn"]),
    ("@rust", &["target"]),
    (
        "@js",
        &[
            "node_modules",
            "bower_components",
            ".next",
            ".nuxt",
            ".svelte-kit",
            ".turbo",
            ".parcel-cache",
            ".yarn/cache",
        ],
    ),
    (
        "@python",
        &[
            "__pycache__",
            ".venv",
            "venv",
            ".tox",
            ".mypy_cache",
            ".pytest_cache",
            ".ruff_cache",
            "*.egg-info",
            ".eggs",
        ],
    ),
    ("@jvm", &[".gradle"]),
    ("@cpp", &["CMakeFiles", "cmake-build-*"]),
    ("@infra", &[".terraform", ".serverless", ".direnv"]),
    ("@build", &["build", "dist", "out"]),
    (
        "@cache",
        &[".cache", ".npm", ".cargo/registry", ".rustup", ".m2", ".gradle/caches"],
    ),
    (
        "@os",
        &[
            "Library",
            "Applications",
            "Movies",
            "Music",
            "Pictures",
            "Public",
            ".Trash",
        ],
    ),
];

/// Entries of group `name` (with the `@`), if it exists.
pub fn group(name: &str) -> Option<&'static [&'static str]> {
    GROUPS.iter().find(|(n, _)| *n == name).map(|(_, e)| *e)
}

/// Visits every group name and its entries.
pub fn each_group(visit: &mut dyn FnMut(&str, &[&str])) {
    for (name, entries) in GROUPS {
        visit(name, entries);
    }
}

/// Expands group names in `items`; other entries pass through.
/// An unknown `@name` is reported as `Err(name)`.
pub fn expand(items: &[String]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for item in items {
        if !item.starts_with('@') {
            out.push(item.clone());
            continue;
        }
        let entries = group(item).ok_or_else(|| item.clone())?;
        out.extend(entries.iter().map(|e| e.to_string()));
    }
    Ok(out)
}
