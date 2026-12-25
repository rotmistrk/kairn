//! Text for `scan show` and `scan groups`.

use std::time::Duration;

use super::effective::Effective;
use super::groups::each_group;

/// Visits one line per setting: value and the layer that set it.
pub fn describe(eff: &Effective, visit: &mut dyn FnMut(&str)) {
    let (time, entries) = eff.budget();
    let lines = [
        ("ignore", eff.ignore().join(" ")),
        ("hide", eff.hide().join(" ")),
        ("repos-depth", eff.repos_depth().to_string()),
        ("poll", eff.poll().map_or("off".to_string(), show_duration)),
        (
            "tree-depth",
            eff.tree_depth().map_or("unlimited".to_string(), |d| d.to_string()),
        ),
        ("budget", format!("{}/{entries}", show_duration(time))),
        (
            "warn",
            if eff.warn() {
                "on"
            } else {
                "off"
            }
            .to_string(),
        ),
    ];
    for (option, value) in lines {
        let origin = eff.origin(option).map_or("default", |l| l.name());
        visit(&format!("{option}: {value} ({origin})"));
    }
}

/// Visits one line per built-in group.
pub fn describe_groups(visit: &mut dyn FnMut(&str)) {
    each_group(&mut |name, entries| visit(&format!("{name}: {}", entries.join(" "))));
}

/// `500ms` below a second, otherwise whole seconds where exact (`10s`).
pub fn show_duration(d: Duration) -> String {
    if d < Duration::from_secs(1) {
        format!("{}ms", d.as_millis())
    } else if d.subsec_millis() == 0 {
        format!("{}s", d.as_secs())
    } else {
        format!("{}s", d.as_secs_f64())
    }
}
