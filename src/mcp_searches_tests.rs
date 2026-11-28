// Marker for mcp-lint: #[cfg(test)]
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::*;
use crate::root_paths::RootPaths;
use crate::task_output::TaskOutput;
use crate::views::results::ResultEntry;

/// A real document from this repository, so pages hold real lines.
const TCL_REFERENCE: &str = include_str!("../doc/tcl-reference.md");
const ROOT: &str = "/work/kairn";
/// Tasks kept in these tests (the `mcp.search-tasks` setting in the app).
const MAX_TASKS: usize = 8;

fn reference_entries() -> Vec<ResultEntry> {
    let path = Path::new(ROOT).join("doc/tcl-reference.md");
    TCL_REFERENCE
        .lines()
        .enumerate()
        .map(|(i, line)| ResultEntry::new(path.clone(), i as u32, 0, line))
        .collect()
}

fn job(out: &Arc<TaskOutput>) -> McpSearchJob {
    McpSearchJob::new(out.clone(), RootPaths::from_paths(vec![PathBuf::from(ROOT)]))
}

fn matches(page: &Value) -> &Vec<Value> {
    page["matches"]
        .as_array()
        .unwrap_or_else(|| panic!("no matches array in {page}"))
}

#[test]
fn finished_search_is_read_in_pages_then_forgotten() {
    let out = TaskOutput::new();
    let mut entries = reference_entries();
    let total = entries.len();
    assert!(total > 250, "reference doc has {total} lines; expected hundreds");
    out.push_entries(&mut entries);
    out.mark_done();
    let mut searches = McpSearches::default();
    let id = searches.start(job(&out), MAX_TASKS);

    let mut read = 0;
    let mut pages = 0;
    loop {
        let page = searches.page(id, 100).unwrap_or_else(|e| panic!("page: {e}"));
        let got = matches(&page).len();
        assert!(got <= 100, "page of {got} exceeds max 100");
        assert_eq!(page["task_id"], id);
        assert_eq!(page["found"], total as u64);
        read += got;
        pages += 1;
        if page["done"] == true {
            break;
        }
    }
    assert_eq!(read, total);
    assert_eq!(pages, total.div_ceil(100));
    assert!(searches.page(id, 100).is_err(), "fully read task must be removed");
}

#[test]
fn matches_carry_display_path_absolute_path_and_one_based_line() {
    let out = TaskOutput::new();
    let mut entries = reference_entries();
    out.push_entries(&mut entries);
    out.mark_done();
    let mut searches = McpSearches::default();
    let id = searches.start(job(&out), MAX_TASKS);
    let page = searches.page(id, 3).unwrap_or_else(|e| panic!("page: {e}"));
    let first = &matches(&page)[0];
    assert_eq!(first["file"], "doc/tcl-reference.md");
    assert_eq!(first["path"], "/work/kairn/doc/tcl-reference.md");
    assert_eq!(first["line"], 1);
    assert_eq!(first["text"], TCL_REFERENCE.lines().next().unwrap_or_default());
}

#[test]
fn running_search_is_not_done_even_when_everything_was_read() {
    let out = TaskOutput::new();
    let mut entries = reference_entries();
    let total = entries.len();
    out.push_entries(&mut entries);
    let mut searches = McpSearches::default();
    let id = searches.start(job(&out), MAX_TASKS);
    let page = searches.page(id, total + 10).unwrap_or_else(|e| panic!("page: {e}"));
    assert_eq!(matches(&page).len(), total);
    assert_eq!(page["done"], false);

    // The worker finishes later; the next read reports it and the task goes.
    out.mark_done();
    let last = searches.page(id, 10).unwrap_or_else(|e| panic!("page: {e}"));
    assert!(matches(&last).is_empty());
    assert_eq!(last["done"], true);
    assert!(searches.page(id, 10).is_err());
}

#[test]
fn cancel_stops_the_worker_and_forgets_the_task() {
    let out = TaskOutput::new();
    let mut searches = McpSearches::default();
    let id = searches.start(job(&out), MAX_TASKS);
    let reply = searches.cancel(id).unwrap_or_else(|e| panic!("cancel: {e}"));
    assert_eq!(reply["cancelled"], true);
    assert!(out.is_cancelled(), "dropping the job must cancel the grep worker");
    assert!(searches.page(id, 10).is_err());
    assert!(searches.cancel(id).is_err());
}

#[test]
fn starting_beyond_the_limit_drops_and_stops_the_oldest() {
    let outputs: Vec<Arc<TaskOutput>> = (0..=MAX_TASKS).map(|_| TaskOutput::new()).collect();
    let mut searches = McpSearches::default();
    let ids: Vec<u64> = outputs.iter().map(|out| searches.start(job(out), MAX_TASKS)).collect();
    assert!(searches.page(ids[0], 10).is_err(), "oldest task must be dropped");
    assert!(outputs[0].is_cancelled());
    for (id, out) in ids.iter().zip(&outputs).skip(1) {
        assert!(searches.page(*id, 10).is_ok(), "task {id} must be kept");
        assert!(!out.is_cancelled());
    }
}
