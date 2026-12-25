// Marker for mcp-lint: #[cfg(test)]
//! Repository discovery follows the scan limits: the Git panel leaves out
//! repositories under an ignored directory or below `repos-depth`.

use std::fs;
use std::path::Path;

use kairn::scan::limits::ScanLimits;
use kairn::scripting::ScriptEngine;
use kairn::views::git_changes::GitChangesData;
use txv_widgets::tree_view::TreeData;

fn repo_with_change(path: &Path, file: &str) {
    fs::create_dir_all(path).unwrap();
    git2::Repository::init(path).unwrap();
    fs::write(path.join(file), "x\n").unwrap();
}

fn labels(data: &GitChangesData) -> String {
    (0..data.visible_count())
        .map(|row| data.label(data.visible_id(row)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn panel(root: &Path, rule: &str) -> String {
    let mut engine = ScriptEngine::new(None);
    engine.eval(rule).unwrap();
    let mut data = GitChangesData::new(root);
    data.set_limits(ScanLimits::new(engine.scan().clone()));
    data.rebuild_roots(&[root.to_path_buf()]);
    labels(&data)
}

#[test]
fn ignored_directory_hides_its_repositories() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    repo_with_change(&root.join("Library/clone"), "lib-only.txt");
    repo_with_change(&root.join("work/app"), "app-only.txt");
    let before = panel(&root, "set unused 1");
    assert!(before.contains("lib-only") && before.contains("app-only"), "{before}");
    let after = panel(&root, &format!("scan add {} -ignore Library", root.display()));
    assert!(!after.contains("lib-only") && after.contains("app-only"), "{after}");
}

#[test]
fn repos_depth_bounds_the_search() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    repo_with_change(&root.join("near"), "near-file.txt");
    repo_with_change(&root.join("a/far"), "far-file.txt");
    let shown = panel(&root, &format!("scan set {} -repos-depth 1", root.display()));
    assert!(shown.contains("near-file") && !shown.contains("far-file"), "{shown}");
}
