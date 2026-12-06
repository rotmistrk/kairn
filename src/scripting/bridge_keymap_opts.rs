//! `keymap` options (`-label`, `-short`, `-id`, `-priority`) and `keymap prefix`.

use rusticle::error::TclError;
use rusticle::value::TclValue;

use crate::keymap::{PrefixOptions, SharedBindings};

/// `-name value` pairs, in the order given.
pub type TclOptions<'a> = Vec<(&'a str, &'a str)>;

/// Positional words and options.
type SplitArgs<'a> = (&'a [String], TclOptions<'a>);

/// Split `args` into `count` positional words and `-name value` options
/// out of `allowed`. Anything else is an error that names what is allowed.
/// `sub` names the command in messages ("keymap prefix").
pub fn split_options<'a>(
    sub: &str,
    args: &'a [String],
    count: usize,
    allowed: &[&str],
) -> Result<SplitArgs<'a>, TclError> {
    let positional = args.get(..count).ok_or_else(|| usage(sub, count, allowed))?;
    let rest = args.get(count..).unwrap_or(&[]);
    let mut options = Vec::new();
    for pair in rest.chunks(2) {
        let [name, value] = pair else {
            let name = pair.first().map(String::as_str).unwrap_or("");
            return Err(TclError::new(format!("{sub}: option '{name}' needs a value")));
        };
        if !allowed.contains(&name.as_str()) {
            return Err(TclError::new(format!(
                "{sub}: unknown option '{name}' (options: {})",
                allowed.join(" ")
            )));
        }
        options.push((name.as_str(), value.as_str()));
    }
    Ok((positional, options))
}

fn usage(sub: &str, count: usize, allowed: &[&str]) -> TclError {
    TclError::new(format!(
        "{sub}: needs {count} arguments, then options {}",
        allowed.join(" ")
    ))
}

/// The value of option `name`, if given.
pub fn option<'a>(options: &[(&str, &'a str)], name: &str) -> Option<&'a str> {
    options.iter().rev().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

/// Option `name` of `sub` as a number.
pub fn number(sub: &str, name: &str, value: &str) -> Result<i32, TclError> {
    value
        .parse::<i32>()
        .map_err(|_| TclError::new(format!("{sub}: {name} wants a number, got '{value}'")))
}

/// `keymap prefix <class> <keys> ?-id ID? ?-label TEXT? ?-short TEXT? ?-priority N?`
pub fn prefix(bindings: &SharedBindings, args: &[String]) -> Result<TclValue, TclError> {
    const OPTIONS: &[&str] = &["-id", "-label", "-short", "-priority"];
    let (pos, options) = split_options("keymap prefix", args, 2, OPTIONS)?;
    let [class, keys] = pos else {
        return Err(usage("keymap prefix", 2, OPTIONS));
    };
    let priority = match option(&options, "-priority") {
        Some(p) => Some(number("keymap prefix", "-priority", p)?),
        None => None,
    };
    let opts = PrefixOptions {
        id: option(&options, "-id").map(str::to_string),
        label: option(&options, "-label").map(str::to_string),
        short: option(&options, "-short").map(str::to_string),
        priority,
    };
    let result = bindings.write(|reg| reg.declare_prefix(class, keys, opts));
    match result.and_then(|r| r) {
        Ok(()) => Ok(TclValue::Str(String::new())),
        Err(e) => Err(TclError::new(format!("keymap prefix {class} {keys}: {e}"))),
    }
}
