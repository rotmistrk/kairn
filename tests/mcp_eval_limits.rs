// Marker for mcp-lint: #[cfg(test)]
//! A script an agent sends to MCP `eval_tcl` runs within `mcp.eval-commands`
//! and `mcp.eval-ms`: an endless loop fails instead of freezing kairn, and
//! the limits end with that script.

mod helpers;

use std::time::{Duration, Instant};

use helpers::{temp_project, TestHarness};
use kairn::mcp::commands::{McpAction, McpCommandQueue};
use kairn::scripting::eval_limits::EvalLimits;
use txv_core::run::Waker;

fn harness(limits: EvalLimits) -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("README.md", "x\n")]);
    let mut h = TestHarness::new(dir.path());
    h.state.set_mcp_commands(McpCommandQueue::new(Waker::noop()));
    h.state.settings_mut().set_mcp_eval(limits);
    (dir, h)
}

fn eval(h: &mut TestHarness, script: &str) -> Result<serde_json::Value, String> {
    h.exec_mcp(McpAction::EvalTcl {
        script: script.to_string(),
    })
}

#[test]
fn an_endless_loop_stops_at_the_command_limit() {
    let (_dir, mut h) = harness(EvalLimits::new(10_000, Duration::from_secs(30)));
    let err = eval(&mut h, "while 1 {}").unwrap_err();
    assert!(err.contains("command limit exceeded"), "{err}");
}

#[test]
fn a_slow_script_stops_at_the_time_limit() {
    let (_dir, mut h) = harness(EvalLimits::new(u64::MAX, Duration::from_millis(100)));
    let start = Instant::now();
    let err = eval(&mut h, "while 1 {}").unwrap_err();
    assert!(err.contains("time limit exceeded"), "{err}");
    assert!(start.elapsed() < Duration::from_secs(5), "took {:?}", start.elapsed());
}

#[test]
fn the_limits_end_with_the_agents_script() {
    let (_dir, mut h) = harness(EvalLimits::new(10_000, Duration::from_secs(30)));
    assert!(eval(&mut h, "while 1 {}").is_err());
    assert_eq!(
        eval(&mut h, "set a 7").unwrap()["result"],
        "7",
        "a new script gets the limit afresh"
    );
    let mine = "set n 0\nwhile {$n < 20000} { incr n }\nset n";
    let result = h.state.script_mut().eval(mine);
    assert_eq!(result, Ok("20000".to_string()), "kairn's own scripts are not limited");
}
