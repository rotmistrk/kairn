//! Grep — pure Rust async project search. No external tools.
//! Uses `ignore` crate (respects .gitignore) + `regex` for matching.
//! Supports POSIX-style flags: -i (case-insensitive), -E (extended/default),
//! -F (fixed string), -w (word boundary); -a, -l, -n, -H are accepted and
//! ignored (every root is searched, results always show file and line).
//! Quoting: "Few Words" or 'single quotes' for patterns with spaces.

use std::path::PathBuf;
use std::sync::Arc;
use std::thread;

use regex::RegexBuilder;
use txv_core::run::Waker;

use crate::grep_worker;
use crate::scan::effective::Effective;
use crate::scan::limits::ScanLimits;
use crate::task_output::TaskOutput;

/// Parsed grep options.
struct GrepOpts {
    pattern: String,
    case_insensitive: bool,
    fixed_string: bool,
    word_boundary: bool,
}

/// Parse a grep command line (POSIX-style flags + pattern).
/// Supports: -i, -E, -F, -w, and quoted patterns.
fn parse_grep_args(input: &str) -> Result<GrepOpts, String> {
    let words = shell_words::split(input).map_err(|e| format!("Bad quoting: {e}"))?;
    let mut case_insensitive = false;
    let mut fixed_string = false;
    let mut word_boundary = false;
    let mut pattern_parts: Vec<String> = Vec::new();
    let mut flags_done = false;

    for word in &words {
        if flags_done || !word.starts_with('-') || word.len() <= 1 || word.starts_with("--") {
            flags_done = true;
            pattern_parts.push(word.clone());
            continue;
        }
        for ch in word[1..].chars() {
            match ch {
                'i' => case_insensitive = true,
                'E' => {} // extended regex is default
                'F' => fixed_string = true,
                'w' => word_boundary = true,
                // -a (all roots) is the default; results always show file and line.
                'a' | 'n' | 'l' | 'H' => {}
                _ => return Err(format!("Unknown flag: -{ch}")),
            }
        }
    }

    if pattern_parts.is_empty() {
        return Err("No pattern specified".to_string());
    }

    let pattern = pattern_parts.join(" ");
    Ok(GrepOpts {
        pattern,
        case_insensitive,
        fixed_string,
        word_boundary,
    })
}

/// Build a regex from parsed options.
fn build_regex(opts: &GrepOpts) -> Result<regex::Regex, String> {
    let mut pat = if opts.fixed_string {
        regex::escape(&opts.pattern)
    } else {
        opts.pattern.clone()
    };

    if opts.word_boundary {
        pat = format!(r"\b{pat}\b");
    }

    RegexBuilder::new(&pat)
        .case_insensitive(opts.case_insensitive)
        .build()
        .map_err(|e| format!("Invalid regex: {e}"))
}

/// Parse a grep command line into the regex it searches for.
/// Example inputs: `-i "hello world"`, `-iF fixed`, `-w MyStruct`
pub fn parse_pattern(input: &str) -> Result<regex::Regex, String> {
    build_regex(&parse_grep_args(input)?)
}

/// Start a search for a grep command line. Bad flags or an invalid pattern
/// are reported here, before anything runs.
pub fn grep_async(
    input: &str,
    roots: &[PathBuf],
    limits: &ScanLimits,
    waker: Waker,
) -> Result<Arc<TaskOutput>, String> {
    grep_regex(parse_pattern(input)?, roots, limits, waker)
}

/// Start a search for `re` across `roots` (within their scan limits) on a
/// worker thread.
pub fn grep_regex(
    re: regex::Regex,
    roots: &[PathBuf],
    limits: &ScanLimits,
    waker: Waker,
) -> Result<Arc<TaskOutput>, String> {
    let out = TaskOutput::new();
    let worker_out = out.clone();
    let roots: Vec<(PathBuf, Effective)> = roots.iter().map(|r| (r.clone(), limits.for_root(r))).collect();
    thread::Builder::new()
        .name("grep".to_string())
        .spawn(move || grep_worker::run(&re, &roots, &worker_out, &waker))
        .map_err(|e| format!("cannot start grep thread: {e}"))?;
    Ok(out)
}

#[cfg(test)]
#[path = "grep_tests.rs"]
mod tests;
