//! `kairn --report-event`: run by an agent's hook, tells the running kairn what
//! happened. It must never disturb the agent: it always exits 0 (a non-zero exit
//! blocks the prompt) and prints only the context kairn sends back with
//! `kiro.context on` (stdout goes to the model).

use std::env;
use std::io::{stdin, BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use serde_json::{json, Value};

use crate::agent_detail::tool_detail;
use crate::mcp::log::log;

/// Longest hook JSON read from stdin, in bytes.
const MAX_INPUT: u64 = 1 << 20;

/// Connect, write and read timeout.
const TIMEOUT: Duration = Duration::from_secs(2);

/// The JSON-RPC line for one hook event, or `None` when there is nothing to
/// report: no tab (not run from kairn), bad JSON, or no session id.
pub fn build_request(tab: &str, hook_json: &str) -> Option<String> {
    if tab.is_empty() {
        return None;
    }
    let event: Value = serde_json::from_str(hook_json).ok()?;
    let session_id = event.get("session_id").and_then(Value::as_str)?;
    let name = event.get("hook_event_name").and_then(Value::as_str).unwrap_or("");
    let request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "kairn/agent_event",
        "params": {"tab": tab, "session_id": session_id, "event": name, "detail": tool_detail(&event)},
    });
    Some(request.to_string())
}

/// Send `line` to the kairn at `socket` and wait for its answer.
pub fn send(socket: &Path, line: &str) -> std::io::Result<String> {
    let stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    let mut writer = stream.try_clone()?;
    writeln!(writer, "{line}")?;
    writer.flush()?;
    let mut answer = String::new();
    BufReader::new(stream).read_line(&mut answer)?;
    Ok(answer)
}

/// The context text in kairn's answer, if any.
pub fn context_of(answer: &str) -> Option<String> {
    let reply: Value = serde_json::from_str(answer).ok()?;
    let text = reply["result"]["context"].as_str()?;
    Some(text.to_string()).filter(|t| !t.trim().is_empty())
}

/// Entry point of `--report-event`. Returns the exit code: always 0.
pub fn run() -> i32 {
    let tab = env::var("KAIRN_TAB").unwrap_or_default();
    let socket = env::var("KAIRN_MCP_SOCKET").unwrap_or_default();
    if tab.is_empty() || socket.is_empty() {
        return 0;
    }
    let mut input = String::new();
    if let Err(e) = stdin().take(MAX_INPUT).read_to_string(&mut input) {
        log("report-event", &format!("reading stdin: {e}"));
        return 0;
    }
    let Some(line) = build_request(&tab, &input) else {
        log("report-event", "no session id in the hook input");
        return 0;
    };
    match send(Path::new(&socket), &line) {
        // Kiro adds what a hook prints to the prompt: the context, if kairn sent one.
        Ok(answer) => {
            if let Some(text) = context_of(&answer) {
                println!("{text}");
            }
        }
        Err(e) => log("report-event", &format!("sending to {socket}: {e}")),
    }
    0
}
