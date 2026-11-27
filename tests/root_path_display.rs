//! Locations in lists (grep results, Problems) use the file tree's root
//! names: `rootName:path` in a multi-root workspace, plain relative paths
//! with one root.

mod fixtures;
mod helpers;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use helpers::TestHarness;
use kairn::commands::CM_DIAGNOSTIC;
use kairn::lsp::diagnostics::{Diagnostic, Severity};
use txv_core::event::{KeyCode, KeyMod};

fn write(root: &Path, rel: &str, content: &str) {
    let full = root.join(rel);
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir: {e}"));
    }
    std::fs::write(full, content).unwrap_or_else(|e| panic!("write {rel}: {e}"));
}

fn key(h: &mut TestHarness, code: KeyCode, mods: KeyMod) {
    h.inject_key(code, mods);
    h.run_cycles(2);
}

fn mx(h: &mut TestHarness, cmd: &str) {
    key(h, KeyCode::Char('x'), KeyMod::ALT);
    h.inject_str(cmd);
    key(h, KeyCode::Enter, KeyMod::default());
}

fn wait_for_screen(h: &mut TestHarness, text: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !h.contains(text) {
        assert!(Instant::now() < deadline, "never showed {text:?}:\n{}", h.screen_text());
        std::thread::sleep(Duration::from_millis(10));
        h.run_cycles(1);
    }
}

const APP_ROUTES: &str = "\
import { Router } from './router';

export function routes(router: Router) {
  router.get('/health', () => 'ok');
  // TODO(api): add /metrics once the exporter lands
  router.get('/users', listUsers);
}
";

const LIB_FETCH: &str = "\
export async function fetchJson(url: string) {
  const res = await fetch(url);
  // TODO(api): retry on 503 with backoff
  return res.json();
}
";

/// Two roots with the same directory name, so labels must be disambiguated
/// (`app/web`, `lib/web`) exactly as the file tree shows them.
fn two_web_roots() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let dir = tempfile::TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let base = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    let app = base.join("app/web");
    let lib = base.join("lib/web");
    write(&app, "src/routes.ts", APP_ROUTES);
    write(&lib, "src/fetch.ts", LIB_FETCH);
    (dir, app, lib)
}

fn multi_root_harness(app: &Path, lib: &Path) -> TestHarness {
    let mut h = TestHarness::with_size(app, 140, 40);
    h.run_cycles(2);
    mx(&mut h, &format!("add-root {}", lib.display()));
    h.run_cycles(3);
    h
}

#[test]
fn grep_results_name_the_root_like_the_file_tree() {
    let (_dir, app, lib) = two_web_roots();
    let mut h = multi_root_harness(&app, &lib);
    // The file tree's root rows carry the same names the results use.
    assert!(
        h.contains("● app/web") && h.contains("● lib/web"),
        "tree root labels:\n{}",
        h.screen_text()
    );
    mx(&mut h, "grep -F 'TODO(api)'");
    wait_for_screen(&mut h, "2 matches in");
    assert!(h.contains("app/web:src/routes.ts:5:"), "{}", h.screen_text());
    assert!(h.contains("lib/web:src/fetch.ts:3:"), "{}", h.screen_text());
}

#[test]
fn problems_name_the_root_in_a_multi_root_workspace() {
    let (_dir, app, lib) = two_web_roots();
    let mut h = multi_root_harness(&app, &lib);
    let uri = lib.join("src/fetch.ts").to_string_lossy().to_string();
    let diags = vec![Diagnostic::new(
        2,
        2,
        9,
        Severity::Warning,
        "unhandled promise rejection",
    )];
    h.program
        .sink()
        .push_command(CM_DIAGNOSTIC, Some(Box::new((uri, diags))));
    h.run_cycles(3);
    mx(&mut h, "problems");
    assert!(h.contains("lib/web:src/fetch.ts:3"), "{}", h.screen_text());
}

#[test]
fn single_root_results_stay_relative() {
    let (_dir, app, _lib) = two_web_roots();
    let mut h = TestHarness::with_size(&app, 140, 40);
    h.run_cycles(2);
    mx(&mut h, "grep -F 'TODO(api)'");
    wait_for_screen(&mut h, "1 matches in");
    let starts_row = (0..40).any(|y| h.row(y).starts_with("src/routes.ts:5:"));
    assert!(starts_row, "plain relative location:\n{}", h.screen_text());
    assert!(
        !h.contains("web:src/routes.ts"),
        "no root prefix with one root:\n{}",
        h.screen_text()
    );
}
