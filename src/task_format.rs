//! Text for a background task's progress: tab badge and status line.

use std::time::Duration;

use crate::task_progress::{TaskKind, TaskProgress, TaskState};

/// Tab badge while the task runs: spinner, elapsed time, and matches / lines
/// checked (search) or output lines (build). `None` once it has ended (the
/// view's status line has the totals).
pub fn badge_text(p: &TaskProgress, kind: TaskKind, spinner: char) -> Option<String> {
    if p.state() != TaskState::Running {
        return None;
    }
    let time = elapsed(p.elapsed());
    Some(match kind {
        TaskKind::Search => format!(" {spinner} {time} {}/{}", compact(p.matches()), compact(p.lines())),
        TaskKind::Build => format!(" {spinner} {time} {}", compact(p.matches())),
    })
}

/// One-line summary for the view's status line.
pub fn status_text(p: &TaskProgress, kind: TaskKind) -> String {
    match kind {
        TaskKind::Search => search_status(p),
        TaskKind::Build => build_status(p),
    }
}

fn search_status(p: &TaskProgress) -> String {
    let time = elapsed(p.elapsed());
    let counts = format!(
        "{} matches in {} lines ({time})",
        grouped(p.matches()),
        grouped(p.lines())
    );
    match p.state() {
        TaskState::Running => format!("⟳ Searching… {counts}   Ctrl-C: stop"),
        TaskState::Done if p.matches() == 0 => format!("✗ No matches in {} lines ({time})", grouped(p.lines())),
        TaskState::Done => format!("✓ {counts}"),
        TaskState::Stopped => format!("■ Stopped: {counts}"),
    }
}

fn build_status(p: &TaskProgress) -> String {
    let output = format!("{} lines of output ({})", grouped(p.matches()), elapsed(p.elapsed()));
    match (p.state(), p.exit_code()) {
        (TaskState::Running, _) => format!("⟳ Running… {output}   Ctrl-C: stop"),
        (TaskState::Stopped, _) => format!("■ Stopped: {output}"),
        (TaskState::Done, Some(0)) => format!("✓ Exit 0: {output}"),
        (TaskState::Done, Some(code)) => format!("✗ Exit {code}: {output}"),
        (TaskState::Done, None) => format!("✗ Failed: {output}"),
    }
}

/// Whether the ended task should read as a failure (red status line).
pub fn is_failure(p: &TaskProgress, kind: TaskKind) -> bool {
    match kind {
        TaskKind::Search => p.state() == TaskState::Done && p.matches() == 0,
        TaskKind::Build => p.state() == TaskState::Done && p.exit_code() != Some(0),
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
