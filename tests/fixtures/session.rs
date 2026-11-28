//! An editor tab on a real file in a temp project, driven by keys.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

use txv_core::event::{KeyCode, KeyMod};

use crate::fixtures::keys::colon;
use crate::fixtures::tabs::open;
use crate::helpers::TestHarness;

/// A project with one document, open and focused in the center panel.
pub struct Session {
    _dir: tempfile::TempDir,
    pub file: PathBuf,
    pub h: TestHarness,
}

/// Open `docs/<name>` holding `content` in a `width` x `height` terminal.
pub fn open_session(name: &str, content: &str, width: u16, height: u16) -> Session {
    open_session_with(name, content, width, height, |_| {})
}

/// Like [`open_session`], with `tune` run on the harness before the file
/// opens (to change settings the tab starts with).
pub fn open_session_with(
    name: &str,
    content: &str,
    width: u16,
    height: u16,
    tune: impl FnOnce(&mut TestHarness),
) -> Session {
    let dir = tempfile::TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    let file = root.join("docs").join(name);
    fs::create_dir_all(file.parent().unwrap_or(&root)).unwrap_or_else(|e| panic!("mkdir: {e}"));
    fs::write(&file, content).unwrap_or_else(|e| panic!("write: {e}"));
    let mut h = TestHarness::with_size(&root, width, height);
    tune(&mut h);
    h.run_cycles(2);
    open(&mut h, &file);
    h.inject_key(KeyCode::F(3), KeyMod::default());
    h.run_cycles(2);
    Session { _dir: dir, file, h }
}

impl Session {
    /// `:w`, then the file's text.
    pub fn saved(&mut self) -> String {
        colon(&mut self.h, "w");
        read(&self.file)
    }

    /// The file's text on disk, without saving.
    pub fn on_disk(&self) -> String {
        read(&self.file)
    }
}

pub fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}
