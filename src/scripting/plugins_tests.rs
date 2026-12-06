// Marker for mcp-lint: #[cfg(test)]
//! Plugin discovery: name order, and a project plugin replaces a home one.

use std::fs;
use std::path::Path;

use super::PluginManager;

fn plugin(dir: &Path, name: &str) {
    let path = dir.join(name);
    fs::create_dir_all(&path).unwrap_or_else(|e| panic!("mkdir {name}: {e}"));
    fs::write(path.join("init.tcl"), "proc noop {} {}\n").unwrap_or_else(|e| panic!("write {name}: {e}"));
}

fn manager(dirs: &[&Path]) -> PluginManager {
    PluginManager {
        plugins: Default::default(),
        plugin_dirs: dirs.iter().map(|d| d.to_path_buf()).collect(),
    }
}

#[test]
fn plugins_are_found_in_name_order() {
    let home = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    for name in ["zeta", "alpha", "mid"] {
        plugin(home.path(), name);
    }
    let found = manager(&[home.path()]).discover_plugins();
    assert_eq!(found.keys().collect::<Vec<_>>(), ["alpha", "mid", "zeta"]);
}

#[test]
fn a_project_plugin_replaces_a_home_plugin_of_the_same_name() {
    let home = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let project = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    plugin(home.path(), "lint");
    plugin(project.path(), "lint");
    let found = manager(&[home.path(), project.path()]).discover_plugins();
    let path = found.get("lint").map(|p| p.starts_with(project.path()));
    assert_eq!(path, Some(true), "{found:?}");
}
