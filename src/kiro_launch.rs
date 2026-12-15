//! `M-x kiro` arguments that kairn consumes itself.

/// Take `--name NAME` / `--name=NAME` out of `args`. Returns the name (if any)
/// and the remaining arguments in their order.
///
/// # Errors
/// A message for a `--name` without a usable value.
pub fn split_name<'a>(args: &[&'a str]) -> Result<(Option<String>, Vec<&'a str>), String> {
    let mut name = None;
    let mut rest = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = args[i];
        if let Some(value) = arg.strip_prefix("--name=") {
            name = Some(checked(value)?);
        } else if arg == "--name" {
            i += 1;
            name = Some(checked(args.get(i).copied().unwrap_or(""))?);
        } else {
            rest.push(arg);
        }
        i += 1;
    }
    Ok((name, rest))
}

/// A tab name: not empty, no whitespace, no `:` (the title is `Kiro:NAME`).
fn checked(value: &str) -> Result<String, String> {
    if value.is_empty() || value.starts_with("--") {
        return Err("--name needs a value".to_string());
    }
    if value.chars().any(|c| c.is_whitespace() || c == ':') {
        return Err(format!("--name {value:?}: no spaces or ':' in a tab name"));
    }
    Ok(value.to_string())
}

/// The tab title for a launch: `Kiro:NAME`.
pub fn title_for(name: &str) -> String {
    format!("Kiro:{name}")
}

#[cfg(test)]
#[path = "kiro_launch_tests.rs"]
mod tests;
