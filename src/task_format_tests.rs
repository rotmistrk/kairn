// Marker for mcp-lint: #[cfg(test)]
use std::time::Duration;

use super::*;

fn progress(state: TaskState, matches: u64, lines: u64, secs: f64) -> TaskProgress {
    TaskProgress::new(state, matches, lines, Duration::from_secs_f64(secs))
}

#[test]
fn badge_shows_spinner_elapsed_matches_and_lines_while_running() {
    let p = progress(TaskState::Running, 1_234, 4_100_000, 12.4);
    assert_eq!(
        badge_text(&p, TaskKind::Search, '◐').as_deref(),
        Some(" ◐ 12s 1.2k/4.1M")
    );
}

#[test]
fn badge_disappears_when_task_ends() {
    assert_eq!(
        badge_text(&progress(TaskState::Done, 5, 90, 1.0), TaskKind::Search, '◐'),
        None
    );
    assert_eq!(
        badge_text(&progress(TaskState::Stopped, 5, 90, 1.0), TaskKind::Build, '◐'),
        None
    );
}

#[test]
fn status_line_per_state() {
    assert_eq!(
        status_text(&progress(TaskState::Running, 42, 12_345, 3.3), TaskKind::Search),
        "⟳ Searching… 42 matches in 12,345 lines (3.3s)   Ctrl-C: stop"
    );
    assert_eq!(
        status_text(&progress(TaskState::Done, 1_500, 1_234_567, 75.0), TaskKind::Search),
        "✓ 1,500 matches in 1,234,567 lines (1m15s)"
    );
    assert_eq!(
        status_text(&progress(TaskState::Done, 0, 800, 0.4), TaskKind::Search),
        "✗ No matches in 800 lines (0.4s)"
    );
    assert_eq!(
        status_text(&progress(TaskState::Stopped, 7, 3_000, 4_000.0), TaskKind::Search),
        "■ Stopped: 7 matches in 3,000 lines (1h06m)"
    );
}

#[test]
fn number_formats() {
    assert_eq!(
        (compact(999), compact(1_000), compact(2_000_000_000)),
        ("999".into(), "1.0k".into(), "2.0G".into())
    );
    assert_eq!(
        (grouped(0), grouped(1_000), grouped(98_765_432)),
        ("0".into(), "1,000".into(), "98,765,432".into())
    );
}

#[test]
fn build_badge_and_status_show_output_lines_and_exit_code() {
    let running = progress(TaskState::Running, 2_400, 0, 42.0);
    assert_eq!(
        badge_text(&running, TaskKind::Build, '◑').as_deref(),
        Some(" ◑ 42s 2.4k")
    );
    assert_eq!(
        status_text(&running, TaskKind::Build),
        "⟳ Running… 2,400 lines of output (42s)   Ctrl-C: stop"
    );
    let failed = progress(TaskState::Done, 87, 0, 3.1).with_exit_code(Some(101));
    assert_eq!(
        status_text(&failed, TaskKind::Build),
        "✗ Exit 101: 87 lines of output (3.1s)"
    );
    assert!(is_failure(&failed, TaskKind::Build));
    let passed = progress(TaskState::Done, 12, 0, 0.5).with_exit_code(Some(0));
    assert_eq!(
        status_text(&passed, TaskKind::Build),
        "✓ Exit 0: 12 lines of output (0.5s)"
    );
    assert!(!is_failure(&passed, TaskKind::Build));
}
