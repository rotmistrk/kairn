// Marker for mcp-lint: #[cfg(test)]
//! `:perf`: off by default, `on` records where time goes, `show` lists it in
//! the message ring, `reset` and `off` do what they say. One test: the
//! recorder is shared by everything in the process.

mod fixtures;
mod helpers;

use fixtures::keys::colon;
use fixtures::session::open_session;
use helpers::TestHarness;

fn ring(h: &TestHarness) -> Vec<String> {
    h.state
        .messages()
        .lock()
        .map(|r| r.entries().iter().map(|m| m.text().to_string()).collect())
        .unwrap_or_default()
}

fn last_report(h: &TestHarness) -> Vec<String> {
    let all = ring(h);
    let from = all.iter().rposition(|m| m.starts_with("perf o")).unwrap_or(0);
    all[from..].to_vec()
}

#[test]
fn perf_records_shows_resets_and_stops() {
    let mut s = open_session("a.md", "# hi\n", 100, 30);
    colon(&mut s.h, "perf");
    assert!(last_report(&s.h)[0].starts_with("perf off"), "{:?}", last_report(&s.h));

    colon(&mut s.h, "perf on 50");
    assert!(ring(&s.h).iter().any(|m| m.contains("recording")), "{:?}", ring(&s.h));
    s.h.run_cycles(5);
    colon(&mut s.h, "perf show");
    let report = last_report(&s.h);
    assert!(
        report[0].starts_with("perf on") && report[0].contains("50.0 ms"),
        "{report:?}"
    );
    for part in ["background tasks", "command", "sync_pty_badges"] {
        assert!(report.iter().any(|l| l.contains(part)), "{part}: {report:?}");
    }

    colon(&mut s.h, "perf off");
    colon(&mut s.h, "perf reset");
    colon(&mut s.h, "perf show");
    let cleared = last_report(&s.h);
    assert!(cleared[0].starts_with("perf off") && cleared.len() == 1, "{cleared:?}");

    colon(&mut s.h, "perf on soon");
    assert!(ring(&s.h).iter().any(|m| m.contains("not a number of milliseconds")));
    colon(&mut s.h, "perf frobnicate");
    assert!(ring(&s.h).iter().any(|m| m.starts_with("usage: perf")));
}
