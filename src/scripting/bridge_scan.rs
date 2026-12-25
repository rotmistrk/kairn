//! Tcl bridge for `scan`: the scan limits of roots (see `doc/f4-design/scan-limits.md`).
//!
//! `scan set|add|del PATTERN -option value ...`, `scan reset PATTERN ?-option?`,
//! `scan show ?PATH?`, `scan groups`. Rules go to the layer being loaded
//! (user config or the project's `.kairn/init.tcl`).

use std::env;
use std::fs;
use std::sync::{Arc, Mutex};

use rusticle::error::TclError;
use rusticle::interpreter::Interpreter;
use rusticle::value::TclValue;

use crate::scan::describe::{describe, describe_groups};
use crate::scan::parse::{parse_change, Verb, OPTIONS};
use crate::scan::pattern::Pattern;
use crate::scan::rule::Rule;
use crate::scan::state::{ScanHandle, ScanState};

use super::StateSnapshot;

const USAGE: &str = "usage: scan set|add|del PATTERN -option value ... | scan reset PATTERN ?-option? \
                     | scan show ?PATH? | scan groups";

pub fn register(interp: &mut Interpreter, scan: ScanHandle, snapshot: Arc<Mutex<StateSnapshot>>) {
    interp.register_fn("scan", move |_interp, args| {
        let words: Vec<String> = args.iter().map(|a| a.as_str().into_owned()).collect();
        let mut state = scan.lock().map_err(|e| TclError::new(e.to_string()))?;
        let text = match words.first().map(String::as_str) {
            Some("set") => edit(&mut state, Verb::Set, args),
            Some("add") => edit(&mut state, Verb::Add, args),
            Some("del") => edit(&mut state, Verb::Del, args),
            Some("reset") => reset(&mut state, &words),
            Some("show") => Ok(show(&state, words.get(1), &snapshot)),
            Some("groups") => Ok(groups()),
            _ => Err(USAGE.to_string()),
        };
        text.map(TclValue::Str).map_err(TclError::new)
    });
}

/// `scan set|add|del PATTERN -option value ...`: every pair is checked
/// before any rule is added, so a bad pair changes nothing.
fn edit(state: &mut ScanState, verb: Verb, args: &[TclValue]) -> Result<String, String> {
    let pattern = args.get(1).map(|a| a.as_str().into_owned()).ok_or(USAGE)?;
    let pairs = &args[2..];
    if pairs.is_empty() || !pairs.len().is_multiple_of(2) {
        return Err(USAGE.to_string());
    }
    let pattern = Pattern::parse(&pattern, state.config().home());
    let mut rules = Vec::new();
    for pair in pairs.chunks(2) {
        let option = option_name(&pair[0].as_str())?;
        let words = pair[1].as_list().map_err(|e| e.message)?;
        let words = words.iter().map(|w| w.as_str().into_owned()).collect();
        rules.push(Rule::new(pattern.clone(), parse_change(verb, &option, words)?));
    }
    let layer = state.layer();
    for rule in rules {
        state.config_mut().push(layer, rule);
    }
    Ok(String::new())
}

/// `scan reset PATTERN ?-option?`: drops the current layer's rules.
fn reset(state: &mut ScanState, words: &[String]) -> Result<String, String> {
    let pattern = words.get(1).ok_or(USAGE)?;
    let option = words.get(2).map(|o| option_name(o)).transpose()?;
    if words.len() > 3 {
        return Err(USAGE.to_string());
    }
    let pattern = Pattern::parse(pattern, state.config().home());
    let layer = state.layer();
    let dropped = state.config_mut().reset(layer, &pattern, option.as_deref());
    Ok(format!("{dropped} {} rule(s) dropped", layer.name()))
}

/// `-ignore` → `ignore`, checked against the known options.
fn option_name(word: &str) -> Result<String, String> {
    match word.strip_prefix('-') {
        Some(name) if OPTIONS.contains(&name) => Ok(name.to_string()),
        _ => Err(format!("unknown option {word} (one of: -{})", OPTIONS.join(" -"))),
    }
}

/// `scan show ?PATH?`: the effective settings of PATH (default: the root).
fn show(state: &ScanState, path: Option<&String>, snapshot: &Arc<Mutex<StateSnapshot>>) -> String {
    let home = state.config().home().to_string();
    let path = match path {
        Some(p) => p.replacen('~', &home, usize::from(p.starts_with('~'))),
        None => default_root(snapshot),
    };
    let path = fs::canonicalize(&path).map_or(path, |p| p.to_string_lossy().into_owned());
    let (eff, errors) = state.config().effective(&path);
    let mut lines = vec![format!("scan settings for {path}:")];
    describe(&eff, &mut |line| lines.push(format!("  {line}")));
    lines.extend(errors);
    lines.join("\n")
}

/// The project root, or the working directory while config loads.
fn default_root(snapshot: &Arc<Mutex<StateSnapshot>>) -> String {
    match snapshot.lock() {
        Ok(snap) if !snap.root_dir.is_empty() => return snap.root_dir.clone(),
        Ok(_) => {}
        Err(e) => log::warn!("scan show: state snapshot unavailable: {e}"),
    }
    env::current_dir().map_or_else(|_| ".".to_string(), |d| d.to_string_lossy().into_owned())
}

fn groups() -> String {
    let mut lines = Vec::new();
    describe_groups(&mut |line| lines.push(line.to_string()));
    lines.join("\n")
}
