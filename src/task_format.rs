//! Text for a background task's progress: tab badge and status line.

use std::time::Duration;

use crate::task_progress::{TaskProgress, TaskState};

/// Tab badge while the task runs: spinner, elapsed time, matches / lines
/// checked. `None` once it has ended (the view's status line has the totals).
pub fn badge_text(p: &TaskProgress, spinner: char) -> Option<String> {
    (p.state() == TaskState::Running).then(|| {
        format!(
            " {spinner} {} {}/{}",
            elapsed(p.elapsed()),
            compact(p.matches()),
            compact(p.lines())
        )
    })
}

/// One-line summary for the view's status line.
pub fn status_text(p: &TaskProgress) -> String {
    let counts = format!(
        "{} matches in {} lines ({})",
        grouped(p.matches()),
        grouped(p.lines()),
        elapsed(p.elapsed())
    );
    match p.state() {
        TaskState::Running => format!("⟳ Searching… {counts}   Ctrl-C: stop"),
        TaskState::Done if p.matches() == 0 => format!(
            "✗ No matches in {} lines ({})",
            grouped(p.lines()),
            elapsed(p.elapsed())
        ),
        TaskState::Done => format!("✓ {counts}"),
        TaskState::Stopped => format!("■ Stopped: {counts}"),
    }
}

/// `950`, `12.3k`, `4.1M`, `2.0G`.
pub fn compact(n: u64) -> String {
    const UNITS: [(u64, &str); 3] = [(1_000_000_000, "G"), (1_000_000, "M"), (1_000, "k")];
    for (size, unit) in UNITS {
        if n >= size {
            return format!("{:.1}{unit}", n as f64 / size as f64);
        }
    }
    n.to_string()
}

/// `1,234,567`.
pub fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// `0.4s`, `12s`, `3m05s`, `1h02m`.
pub fn elapsed(d: Duration) -> String {
    let secs = d.as_secs();
    if secs < 10 {
        format!("{:.1}s", d.as_secs_f64())
    } else if secs < 60 {
        format!("{secs}s")
    } else if secs < 3600 {
        format!("{}m{:02}s", secs / 60, secs % 60)
    } else {
        format!("{}h{:02}m", secs / 3600, (secs % 3600) / 60)
    }
}

#[cfg(test)]
#[path = "task_format_tests.rs"]
mod tests;
