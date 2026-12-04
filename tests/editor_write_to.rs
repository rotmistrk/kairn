// Marker for mcp-lint: #[cfg(test)]
//! `:w NAME` in a text editor writes the buffer to NAME, as vim does: the
//! tab keeps its own file and its unsaved state; an existing NAME needs
//! `:w!`; `:wq NAME` writes and closes.

mod fixtures;
mod helpers;

use std::fs;
use std::path::PathBuf;

use fixtures::keys::{colon, escape, keys};
use fixtures::runbook::runbook;
use fixtures::session::{open_session_with, read, Session};
use fixtures::tabs::{center_tabs, tabs_for};

/// Autosave off, so what reaches the tab's own file is only what `:w` writes.
fn session() -> Session {
    open_session_with("runbook.md", &runbook(40), 120, 40, |h| {
        h.state.settings_mut().editor_defaults_mut().set_autosave(false);
    })
}

/// Where a relative name lands: the project root.
fn root_file(s: &Session, name: &str) -> PathBuf {
    let docs = s.file.parent().map(PathBuf::from).unwrap_or_default();
    docs.parent().map(PathBuf::from).unwrap_or_default().join(name)
}

fn edit_first_line(s: &mut Session) {
    keys(&mut s.h, "ggIDRAFT: ");
    escape(&mut s.h);
}

#[test]
fn w_name_writes_the_buffer_there_and_the_tab_keeps_its_file() {
    let mut s = session();
    let original = s.on_disk();
    edit_first_line(&mut s);
    colon(&mut s.h, "w draft.md");
    let copy = read(&root_file(&s, "draft.md"));
    assert!(copy.starts_with("DRAFT: "), "the edited buffer was written:\n{copy}");
    assert_eq!(copy.lines().count(), original.lines().count());
    assert_eq!(s.on_disk(), original, "the tab's own file is untouched");
    assert!(
        s.h.screen_text().contains("runbook.md •"),
        "still unsaved, still runbook.md"
    );
    assert!(s.h.screen_text().contains("Wrote"), "{}", s.h.row(39));
    colon(&mut s.h, "w");
    assert!(
        s.on_disk().starts_with("DRAFT: "),
        "plain :w still saves the tab's own file"
    );
}

#[test]
fn an_existing_name_is_kept_unless_the_bang_form_is_used() {
    let mut s = session();
    let target = root_file(&s, "keep.md");
    fs::write(&target, "do not lose me\n").unwrap_or_else(|e| panic!("write: {e}"));
    colon(&mut s.h, "w keep.md");
    assert!(
        s.h.screen_text().contains("keep.md exists; :w! keep.md replaces it"),
        "{}",
        s.h.row(39)
    );
    assert_eq!(read(&target), "do not lose me\n");
    colon(&mut s.h, "w! keep.md");
    assert_eq!(read(&target), s.on_disk(), "replaced with the buffer");
}

#[test]
fn a_missing_directory_is_reported() {
    let mut s = session();
    colon(&mut s.h, "w no/such/dir/x.md");
    assert!(
        s.h.screen_text().contains("Could not write no/such/dir/x.md"),
        "{}",
        s.h.row(39)
    );
}

#[test]
fn wq_name_writes_and_closes_and_asks_when_the_tab_is_unsaved() {
    let mut s = session();
    colon(&mut s.h, "wq final.md");
    assert_eq!(read(&root_file(&s, "final.md")), s.on_disk());
    assert_eq!(tabs_for(&center_tabs(&mut s.h), &s.file), 0, "a clean tab closes");

    let mut dirty = session();
    edit_first_line(&mut dirty);
    colon(&mut dirty.h, "wq final2.md");
    assert!(read(&root_file(&dirty, "final2.md")).starts_with("DRAFT: "));
    assert!(
        dirty.h.screen_text().contains("Save changes?"),
        "the unsaved tab asks before closing"
    );
}
