//! Grep worker thread: walks the roots and scans files line by line.
//!
//! No result limits. Between files and every `LINE_CHUNK` lines the worker
//! publishes its line count and checks for cancellation, so Ctrl-C or
//! closing the results tab stops it within a few milliseconds even inside a
//! large file.

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ignore::WalkBuilder;

use crate::scan::effective::Effective;
use crate::scan::walk::skip_ignored;
use regex::Regex;
use txv_core::run::Waker;

use crate::task_output::TaskOutput;
use crate::views::results::ResultEntry;

/// Lines between progress updates and cancellation checks.
const LINE_CHUNK: u64 = 4096;
/// Results handed to the UI at once when a file has many matches.
const BATCH: usize = 256;
/// Characters of a matching line kept for display.
const TEXT_CHARS: usize = 200;

/// Search every root, then mark the task done.
pub(crate) fn run(re: &Regex, roots: &[(PathBuf, Effective)], out: &Arc<TaskOutput>, waker: &Waker) {
    for (root, limits) in roots {
        if !search_root(root, limits, re, out, waker) {
            break;
        }
    }
    out.mark_done();
    waker.wake();
}

/// Returns false when cancelled. Entries in the root's `ignore` list are skipped.
fn search_root(root: &Path, limits: &Effective, re: &Regex, out: &Arc<TaskOutput>, waker: &Waker) -> bool {
    // Sorted walk: results come out in path order on every filesystem and run.
    let mut builder = WalkBuilder::new(root);
    builder
        .hidden(true)
        .git_ignore(true)
        .git_global(true)
        .sort_by_file_name(|a, b| a.cmp(b));
    let walker = skip_ignored(&mut builder, root, limits).build();
    let mut batch = Vec::new();
    for entry in walker {
        if out.is_cancelled() {
            return false;
        }
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                log::warn!("grep: walking {}: {e}", root.display());
                continue;
            }
        };
        if !entry.file_type().is_some_and(|ft| ft.is_file()) {
            continue;
        }
        let finished = search_path(entry.path(), re, &mut batch, out, waker);
        if !batch.is_empty() {
            out.push_entries(&mut batch);
            waker.wake();
        }
        if !finished {
            return false;
        }
    }
    true
}

/// Open and scan one file. Returns false when cancelled.
fn search_path(path: &Path, re: &Regex, batch: &mut Vec<ResultEntry>, out: &Arc<TaskOutput>, waker: &Waker) -> bool {
    match File::open(path) {
        Ok(file) => search_file(path, file, re, batch, out, waker),
        Err(e) => {
            log::warn!("grep: cannot open {}: {e}", path.display());
            true
        }
    }
}

fn search_file(
    path: &Path,
    file: File,
    re: &Regex,
    batch: &mut Vec<ResultEntry>,
    out: &Arc<TaskOutput>,
    waker: &Waker,
) -> bool {
    let mut unreported: u64 = 0;
    for (line_idx, line) in BufReader::new(file).lines().enumerate() {
        // Not UTF-8: a binary file. Skip the rest of it.
        let Ok(line) = line else {
            break;
        };
        if re.is_match(&line) {
            batch.push(ResultEntry {
                path: path.to_path_buf(),
                line: line_idx as u32,
                col: 0,
                text: line.chars().take(TEXT_CHARS).collect(),
            });
            if batch.len() >= BATCH {
                out.push_entries(batch);
                waker.wake();
            }
        }
        unreported += 1;
        if unreported == LINE_CHUNK {
            out.add_lines(unreported);
            unreported = 0;
            if out.is_cancelled() {
                return false;
            }
        }
    }
    out.add_lines(unreported);
    true
}
