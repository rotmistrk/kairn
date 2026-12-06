//! `statusbar` — choose which key bindings the status bar shows.
//!
//! ```tcl
//! statusbar show <command|prefix-id> ?-priority N? ?-label TEXT? ?-short TEXT? ?-solo?
//! statusbar hide <command|prefix-id>
//! statusbar list               ;# {name ?-priority N? ?-label TEXT? ?-solo?} ...
//! statusbar clear
//! statusbar paging ?-key KEY? ?-every DURATION?   ;# or: statusbar paging off
//! statusbar verbosity ?auto|expanded|compact|abbr?
//! ```
//!
//! The keys come from `keymap`; this only says what to show. A name is a
//! command (`*` matches any text) or the id of a `keymap prefix`. A change
//! shows at once.

use rusticle::error::TclError;
use rusticle::interpreter::Interpreter;
use rusticle::value::TclValue;

use super::bridge_keymap_opts::{number, option, split_options};
use super::bridge_statusbar_paging::paging;
use crate::keymap::{SharedBindings, StatusEntry, StatusLayout, Verbosity, VERBOSITY_WORDS};

pub fn register(interp: &mut Interpreter, bindings: SharedBindings) {
    interp.register_fn("statusbar", move |_interp, args| {
        let words: Vec<String> = args.iter().map(|v| v.as_str().into_owned()).collect();
        let sub = words.first().map(String::as_str).unwrap_or("");
        let rest = words.get(1..).unwrap_or(&[]);
        match sub {
            "show" => show(&bindings, rest),
            "hide" => hide(&bindings, rest),
            "list" => list(&bindings),
            "clear" => change(&bindings, |l| l.clear()),
            "paging" => paging(&bindings, rest),
            "verbosity" => verbosity(&bindings, rest),
            other => Err(TclError::new(format!(
                "statusbar: unknown subcommand '{other}' (show, hide, list, clear, paging, verbosity)"
            ))),
        }
    });
}

const SHOW_OPTIONS: &[&str] = &["-priority", "-label", "-short"];

/// `statusbar show <name> ?-priority N? ?-label TEXT? ?-short TEXT? ?-solo?`
fn show(bindings: &SharedBindings, args: &[String]) -> Result<TclValue, TclError> {
    let solo = args.iter().any(|a| a == "-solo");
    let args: Vec<String> = args.iter().filter(|a| *a != "-solo").cloned().collect();
    let (pos, options) = split_options("statusbar show", &args, 1, SHOW_OPTIONS)?;
    let [name] = pos else {
        return Err(TclError::new(
            "statusbar show: usage: statusbar show <command|prefix-id> ?options?",
        ));
    };
    let mut entry = StatusEntry::new(name)
        .with_label(option(&options, "-label").map(str::to_string))
        .with_short(option(&options, "-short").map(str::to_string));
    if let Some(p) = option(&options, "-priority") {
        entry = entry.with_priority(number("statusbar show", "-priority", p)?);
    }
    if solo {
        entry = entry.solo();
    }
    change(bindings, |l| l.show(entry))
}

fn hide(bindings: &SharedBindings, args: &[String]) -> Result<TclValue, TclError> {
    let [name] = args else {
        return Err(TclError::new(
            "statusbar hide: usage: statusbar hide <command|prefix-id>",
        ));
    };
    let hidden = bindings
        .layout_mut(|l| l.hide(name))
        .map_err(|e| TclError::new(format!("statusbar hide: {e}")))?;
    if !hidden {
        return Err(TclError::new(format!(
            "statusbar hide: '{name}' is not shown (statusbar list)"
        )));
    }
    Ok(TclValue::Str(String::new()))
}

/// Each entry as the words of its `statusbar show`.
fn list(bindings: &SharedBindings) -> Result<TclValue, TclError> {
    let entries = bindings
        .layout(|l| l.entries().to_vec())
        .ok_or_else(|| TclError::new("statusbar list: the layout is not readable (see the log)"))?;
    Ok(TclValue::List(entries.iter().map(entry_words).collect()))
}

fn entry_words(entry: &StatusEntry) -> TclValue {
    let mut words = vec![entry.name().to_string()];
    if let Some(p) = entry.priority() {
        words.extend([String::from("-priority"), p.to_string()]);
    }
    if let Some(label) = entry.labels().long() {
        words.extend([String::from("-label"), label.to_string()]);
    }
    if let Some(short) = entry.labels().short() {
        words.extend([String::from("-short"), short.to_string()]);
    }
    if entry.is_solo() {
        words.push(String::from("-solo"));
    }
    TclValue::List(words.into_iter().map(TclValue::Str).collect())
}

/// `statusbar verbosity ?auto|expanded|compact|abbr?`: set it, or (no
/// word) return it.
fn verbosity(bindings: &SharedBindings, args: &[String]) -> Result<TclValue, TclError> {
    let word = match args {
        [] => {
            let now = bindings.layout(|l| l.verbosity()).unwrap_or_default();
            return Ok(TclValue::Str(now.to_string()));
        }
        [word] => word,
        _ => {
            return Err(TclError::new(format!(
                "statusbar verbosity: usage: statusbar verbosity ?word? ({VERBOSITY_WORDS})"
            )))
        }
    };
    let chosen: Verbosity = word
        .parse()
        .map_err(|e: String| TclError::new(format!("statusbar verbosity: {e}")))?;
    change(bindings, |l| l.set_verbosity(chosen))
}

/// Apply `f` to the layout; a poisoned lock is a Tcl error.
pub(super) fn change(bindings: &SharedBindings, f: impl FnOnce(&mut StatusLayout)) -> Result<TclValue, TclError> {
    bindings
        .layout_mut(f)
        .map(|()| TclValue::Str(String::new()))
        .map_err(|e| TclError::new(format!("statusbar: {e}")))
}
