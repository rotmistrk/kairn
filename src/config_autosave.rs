//! Config: autosave of table and tree tabs (`csv.autosave`,
//! `csv.autosave-delay`, `json.autosave`, `json.autosave-delay`).

use std::time::Duration;

use rusticle::interpreter::Interpreter;

use crate::autosave_settings::AutosaveSettings;
use crate::settings::AppSettings;

/// Read the autosave settings set by the config script. A bad value is
/// reported (logged at WARN) and the default stays.
pub(crate) fn extract_autosave_settings(interp: &Interpreter, settings: &mut AppSettings) {
    settings.csv_autosave = read(interp, "csv", settings.csv_autosave);
    settings.json_autosave = read(interp, "json", settings.json_autosave);
}

fn read(interp: &Interpreter, prefix: &str, current: AutosaveSettings) -> AutosaveSettings {
    let enabled_var = format!("{prefix}.autosave");
    let delay_var = format!("{prefix}.autosave-delay");
    let enabled = match interp.get_var(&enabled_var) {
        Some(val) => val.as_bool().unwrap_or_else(|_| {
            log::warn!("config: {enabled_var} must be true or false, got '{}'", val.as_str());
            current.enabled()
        }),
        None => current.enabled(),
    };
    let delay = match interp.get_var(&delay_var) {
        Some(val) => match val
            .as_int()
            .ok()
            .and_then(|n| u64::try_from(n).ok())
            .filter(|n| *n >= 1)
        {
            Some(n) => Duration::from_secs(n),
            None => {
                log::warn!("config: {delay_var} must be a whole number of seconds, at least 1");
                current.delay()
            }
        },
        None => current.delay(),
    };
    AutosaveSettings::new(enabled, delay)
}

#[cfg(test)]
#[path = "config_autosave_tests.rs"]
mod tests;
