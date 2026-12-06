//! `keymap` — change and read the live key bindings.
//!
//! ```tcl
//! keymap bind ?-tcl? <class> <keys> <action|command|script>
//! keymap unbind <class> <keys>
//! keymap prefix <class> <keys> ?-id ID? ?-label TEXT? ?-short TEXT? ?-priority N?
//! keymap list <class>        ;# {keys target} ...
//! keymap actions <class>     ;# {name help} ...
//! keymap classes
//! ```
//!
//! Every refusal is a Tcl error (in M-x: status bar and messages; in
//! `init.tcl`: with the file and line). A change applies at once.

use rusticle::error::TclError;
use rusticle::interpreter::Interpreter;
use rusticle::value::TclValue;

use super::bridge_keymap_opts::{option, prefix, split_options};
use crate::keymap::{BindSpec, SharedBindings};

pub fn register(interp: &mut Interpreter, bindings: SharedBindings) {
    interp.register_fn("keymap", move |interp, args| {
        let words: Vec<String> = args.iter().map(|v| v.as_str().into_owned()).collect();
        let sub = words.first().map(String::as_str).unwrap_or("");
        let rest = words.get(1..).unwrap_or(&[]);
        match sub {
            "bind" => bind(interp, &bindings, rest),
            "unbind" => unbind(&bindings, rest),
            "prefix" => prefix(&bindings, rest),
            "list" => list(&bindings, rest),
            "actions" => actions(&bindings, rest),
            "classes" => classes(&bindings),
            other => Err(TclError::new(format!(
                "keymap: unknown subcommand '{other}' (bind, unbind, prefix, list, actions, classes)"
            ))),
        }
    });
}

const BIND_USAGE: &str =
    "usage: keymap bind ?-tcl? <class> <keys> <action|command|script> ?-label TEXT? ?-short TEXT? \
                          (e.g. keymap bind global F9 build -label {~%k~:Build})";

fn bind(interp: &mut Interpreter, bindings: &SharedBindings, args: &[String]) -> Result<TclValue, TclError> {
    let (prefer_tcl, args) = match args.split_first() {
        Some((flag, rest)) if flag == "-tcl" => (true, rest),
        _ => (false, args),
    };
    let Ok((pos, options)) = split_options("keymap bind", args, 3, &["-label", "-short"]) else {
        return Err(TclError::new(format!("keymap bind: {BIND_USAGE}")));
    };
    let [class, keys, text] = pos else {
        return Err(TclError::new(format!("keymap bind: {BIND_USAGE}")));
    };
    let spec = BindSpec::new(class, keys, text);
    let spec = match option(&options, "-label") {
        Some(label) => spec.with_label(label),
        None => spec,
    };
    let spec = match option(&options, "-short") {
        Some(short) => spec.with_short(short),
        None => spec,
    };
    let spec = if prefer_tcl {
        spec.prefer_tcl()
    } else {
        spec
    };
    let has_tcl = |name: &str| interp.has_command(name) || interp.proc_names().iter().any(|p| p == name);
    let result = bindings.write(|reg| reg.bind(&spec, &has_tcl));
    match result.and_then(|r| r) {
        Ok(_) => Ok(TclValue::Str(String::new())),
        Err(e) => Err(TclError::new(format!("keymap bind {class} {keys}: {e}"))),
    }
}

fn unbind(bindings: &SharedBindings, args: &[String]) -> Result<TclValue, TclError> {
    let [class, keys] = args else {
        return Err(TclError::new("keymap unbind: usage: keymap unbind <class> <keys>"));
    };
    let result = bindings.write(|reg| reg.unbind(class, keys));
    match result.and_then(|r| r) {
        Ok(_) => Ok(TclValue::Str(String::new())),
        Err(e) => Err(TclError::new(format!("keymap unbind {class} {keys}: {e}"))),
    }
}

fn one_class<'a>(sub: &str, args: &'a [String]) -> Result<&'a str, TclError> {
    match args {
        [class] => Ok(class),
        _ => Err(TclError::new(format!("keymap {sub}: usage: keymap {sub} <class>"))),
    }
}

fn pairs(items: Vec<(String, String)>) -> TclValue {
    let list = items
        .into_iter()
        .map(|(a, b)| TclValue::List(vec![TclValue::Str(a), TclValue::Str(b)]))
        .collect();
    TclValue::List(list)
}

fn list(bindings: &SharedBindings, args: &[String]) -> Result<TclValue, TclError> {
    let class = one_class("list", args)?;
    let found = bindings.read(|reg| {
        let entry = reg.class(class)?;
        let rows = entry.table().entries().map(|(seq, target)| {
            let mut row = vec![TclValue::Str(seq.to_string()), TclValue::Str(target.to_string())];
            if let Some(labels) = entry.labels_of(seq) {
                row.push(TclValue::Str(labels.long().unwrap_or_default().to_string()));
                if let Some(short) = labels.short() {
                    row.push(TclValue::Str(short.to_string()));
                }
            }
            TclValue::List(row)
        });
        Ok::<_, String>(rows.collect())
    });
    match found {
        Some(Ok(rows)) => Ok(TclValue::List(rows)),
        Some(Err(e)) => Err(TclError::new(format!("keymap list: {e}"))),
        None => Err(TclError::new(
            "keymap list: the bindings are not readable (see the log)",
        )),
    }
}

fn actions(bindings: &SharedBindings, args: &[String]) -> Result<TclValue, TclError> {
    let class = one_class("actions", args)?;
    let found = bindings.read(|reg| reg.actions(class));
    match found {
        Some(Ok(acts)) => Ok(pairs(
            acts.iter()
                .map(|a| (a.name().to_string(), a.description().to_string()))
                .collect(),
        )),
        Some(Err(e)) => Err(TclError::new(format!("keymap actions: {e}"))),
        None => Err(TclError::new(
            "keymap actions: the bindings are not readable (see the log)",
        )),
    }
}

fn classes(bindings: &SharedBindings) -> Result<TclValue, TclError> {
    let names = bindings
        .read(|reg| reg.class_names().iter().map(|n| TclValue::Str(n.to_string())).collect())
        .unwrap_or_default();
    Ok(TclValue::List(names))
}
