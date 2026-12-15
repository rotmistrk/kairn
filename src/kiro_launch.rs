//! `M-x kiro` arguments that kairn consumes itself: `--name`, `--new`.

use crate::kiro_name::{sanitize_name, KiroName};

/// What kairn takes from `M-x kiro`; `rest` goes to Kiro.
#[derive(Debug, PartialEq, Eq)]
pub struct LaunchArgs<'a> {
    name: Option<KiroName>,
    /// `--new`: start a fresh conversation even when the name has a saved one.
    fresh: bool,
    rest: Vec<&'a str>,
}

impl<'a> LaunchArgs<'a> {
    /// Take `--name NAME` / `--name=NAME` and `--new` out of `args`; the
    /// other arguments keep their order.
    ///
    /// # Errors
    /// A message for a `--name` without a usable value.
    pub fn parse(args: &[&'a str]) -> Result<Self, String> {
        let mut parsed = Self {
            name: None,
            fresh: false,
            rest: Vec::new(),
        };
        let mut i = 0;
        while i < args.len() {
            let arg = args[i];
            if let Some(value) = arg.strip_prefix("--name=") {
                parsed.name = Some(name_value(value)?);
            } else if arg == "--name" {
                i += 1;
                parsed.name = Some(name_value(args.get(i).copied().unwrap_or(""))?);
            } else if arg == "--new" {
                parsed.fresh = true;
            } else {
                parsed.rest.push(arg);
            }
            i += 1;
        }
        Ok(parsed)
    }

    pub fn name(&self) -> Option<&KiroName> {
        self.name.as_ref()
    }
    pub fn fresh(&self) -> bool {
        self.fresh
    }
    pub fn rest(&self) -> &[&'a str] {
        &self.rest
    }
}

fn name_value(value: &str) -> Result<KiroName, String> {
    if value.is_empty() || value.starts_with("--") {
        return Err("--name needs a value".to_string());
    }
    sanitize_name(value)
}

#[cfg(test)]
#[path = "kiro_launch_tests.rs"]
mod tests;
