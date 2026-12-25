//! What `:perf show` prints.

use std::fs;
use std::time::Duration;

use super::PerfLog;

/// Entries listed by `:perf show`.
const TOP: usize = 10;

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// Load average and thread count of this process (Linux; empty elsewhere).
pub fn machine_line() -> String {
    let load = fs::read_to_string("/proc/loadavg")
        .ok()
        .map(|s| s.split_whitespace().take(3).collect::<Vec<_>>().join(" "));
    let threads = fs::read_dir("/proc/self/task").ok().map(|d| d.count());
    match (load, threads) {
        (Some(l), Some(t)) => format!("load {l}, {t} threads"),
        (Some(l), None) => format!("load {l}"),
        _ => String::new(),
    }
}

/// The lines of the report: a header, then the biggest users of time.
pub fn report_lines(log: &PerfLog) -> Vec<String> {
    let mut lines = Vec::new();
    let state = if log.is_on() {
        format!("on, slow calls over {:.1} ms are logged", ms(log.slow()))
    } else {
        "off (`:perf on` starts recording)".to_string()
    };
    let machine = machine_line();
    let sep = if machine.is_empty() {
        ""
    } else {
        "; "
    };
    lines.push(format!("perf {state}{sep}{machine}"));
    for (name, stat) in log.snapshot().into_iter().take(TOP) {
        lines.push(format!(
            "{:>9.1} ms in {:>6} calls (max {:>6.1} ms)  {name}",
            ms(stat.total()),
            stat.count(),
            ms(stat.max())
        ));
    }
    lines
}
