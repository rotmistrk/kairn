//! `:perf [on [MS] | off | reset | show]` — where kairn spends its time.

use std::time::Duration;

use txv_core::message::Message;
use txv_core::program::CommandContext;

use crate::handler::AppState;
use crate::perf::{global, report_lines};

const USAGE: &str = "usage: perf [show | on [MS] | off | reset]";

pub(crate) fn cmd_perf(ctx: &mut CommandContext, _state: &mut AppState, arg: &str) {
    let log = global();
    let mut words = arg.split_whitespace();
    let messages = match (words.next(), words.next()) {
        (None | Some("show"), _) => report_lines(log)
            .into_iter()
            .map(|l| Message::info("perf", l))
            .collect(),
        (Some("on"), ms) => match slow_threshold(ms) {
            Ok(slow) => {
                log.enable(slow);
                vec![Message::info("perf", "recording; `:perf show` lists the biggest users")]
            }
            Err(e) => vec![Message::warn("perf", e)],
        },
        (Some("off"), _) => {
            log.disable();
            vec![Message::info("perf", "stopped (the numbers stay until `:perf reset`)")]
        }
        (Some("reset"), _) => {
            log.reset();
            vec![Message::info("perf", "numbers cleared")]
        }
        _ => vec![Message::warn("perf", USAGE)],
    };
    for m in messages {
        ctx.sink()
            .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(m)));
    }
}

/// `on MS`: the slow-call threshold in milliseconds; none given: the default.
fn slow_threshold(ms: Option<&str>) -> Result<Option<Duration>, String> {
    match ms {
        None => Ok(None),
        Some(text) => text
            .parse::<f64>()
            .ok()
            .filter(|v| *v >= 0.0)
            .map(|v| Some(Duration::from_secs_f64(v / 1000.0)))
            .ok_or_else(|| format!("`{text}` is not a number of milliseconds; {USAGE}")),
    }
}
