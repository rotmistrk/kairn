//! Resolve the text of a binding to a target, or say why it cannot run.
//!
//! Order, as M-x: an action of the class, a kairn command, a Tcl command or
//! proc. `-tcl` (`BindMode::PreferTcl`) and scripts (a braced body with
//! several lines or commands) go to Tcl directly.

use super::bind_mode::BindMode;
use super::bind_target::BindTarget;
use super::class_bindings::ClassBindings;
use crate::handler_exec::dispatch_table;

/// Answers "is there a Tcl command or proc with this name?".
pub type TclLookup<'a> = &'a dyn Fn(&str) -> bool;

/// Resolve `text` for `class`. Errors name what was tried.
pub fn resolve(class: &ClassBindings, text: &str, mode: BindMode, has_tcl: TclLookup) -> Result<BindTarget, String> {
    let text = text.trim();
    let (word, rest) = split_first_word(text);
    if word.is_empty() {
        return Err(String::from(
            "nothing to run: give an action, a command or a Tcl script",
        ));
    }
    if !class.actions().accepts_commands() {
        return only_action(class, word, rest);
    }
    if mode == BindMode::PreferTcl || is_script(text) {
        return tcl_target(word, text, has_tcl);
    }
    let as_action = class.actions().has(word).then(|| action_target(class, word, rest));
    if let Some(Ok(target)) = as_action {
        return Ok(target);
    }
    // `help csv`: not the action `help` with a number, but the M-x line.
    if is_kairn_command(word) || has_tcl(word) {
        return Ok(BindTarget::Command(text.to_string()));
    }
    if let Some(Err(e)) = as_action {
        return Err(e);
    }
    Err(format!(
        "'{word}' is not an action of '{}', a kairn command or a Tcl command (see: keymap actions {})",
        class.name(),
        class.name()
    ))
}

fn only_action(class: &ClassBindings, word: &str, rest: &str) -> Result<BindTarget, String> {
    if class.actions().has(word) {
        return action_target(class, word, rest);
    }
    Err(format!(
        "'{word}' is not an action of '{}'; it binds only its actions (see: keymap actions {})",
        class.name(),
        class.name()
    ))
}

fn tcl_target(word: &str, text: &str, has_tcl: TclLookup) -> Result<BindTarget, String> {
    if has_tcl(word) {
        Ok(BindTarget::Tcl(text.to_string()))
    } else {
        Err(format!(
            "-tcl: no Tcl command or proc '{word}' (define the proc before binding it)"
        ))
    }
}

fn action_target(class: &ClassBindings, word: &str, rest: &str) -> Result<BindTarget, String> {
    if rest.is_empty() {
        return Ok(BindTarget::action(word));
    }
    if !class.actions().takes_number() {
        return Err(format!(
            "action '{word}' of '{}' takes no argument, got '{rest}'",
            class.name()
        ));
    }
    let n = rest
        .parse::<u16>()
        .map_err(|_| format!("action '{word}' takes a number argument, got '{rest}'"))?;
    Ok(BindTarget::Action {
        name: word.to_string(),
        arg: Some(n),
    })
}

/// Several lines or commands: a Tcl script, never an M-x line.
fn is_script(text: &str) -> bool {
    text.contains('\n') || text.contains(';')
}

/// True when `name` is an M-x command (or alias).
pub fn is_kairn_command(name: &str) -> bool {
    dispatch_table().any(|e| e.names().contains(&name))
}

fn split_first_word(text: &str) -> (&str, &str) {
    match text.split_once(char::is_whitespace) {
        Some((word, rest)) => (word, rest.trim()),
        None => (text, ""),
    }
}
