//! The project's Kiro sessions, asked once in the background (`kiro-cli chat
//! --list-sessions -f json` takes over a second), so a restored tab whose
//! session was deleted starts fresh instead of failing.

use std::collections::HashSet;
use std::env;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::Value;

/// What the list says about one session id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Known {
    Yes,
    No,
    /// The list is not in yet, or could not be read.
    Unknown,
}

/// `None` while the list is being read; then the ids, or why there are none.
type Shared = Arc<Mutex<Option<Result<HashSet<String>, String>>>>;

/// The session ids Kiro has for the project directory.
#[derive(Debug, Clone, Default)]
pub struct KiroSessionList {
    shared: Shared,
}

impl KiroSessionList {
    /// Start reading the list with `kiro_cmd` (e.g. `kiro-cli chat`) in `root`.
    /// In tests (`KAIRN_TEST`) nothing is run and the list stays unknown.
    pub fn start(kiro_cmd: &[String], root: &Path) -> Self {
        let list = Self::default();
        if env::var("KAIRN_TEST").is_ok() || kiro_cmd.is_empty() {
            return list;
        }
        let shared = Arc::clone(&list.shared);
        let cmd = kiro_cmd.to_vec();
        let root = root.to_path_buf();
        thread::spawn(move || {
            let result = read_ids(&cmd, &root);
            if let Err(e) = &result {
                log::warn!("kiro sessions: {e}");
            }
            if let Ok(mut guard) = shared.lock() {
                *guard = Some(result);
            }
        });
        list
    }

    /// A list that is already in (tests).
    pub fn with_ids(ids: &[&str]) -> Self {
        let list = Self::default();
        if let Ok(mut guard) = list.shared.lock() {
            *guard = Some(Ok(ids.iter().map(|s| s.to_string()).collect()));
        }
        list
    }

    /// True once the list is in (read or failed).
    pub fn is_ready(&self) -> bool {
        self.shared.lock().is_ok_and(|g| g.is_some())
    }

    pub fn knows(&self, session_id: &str) -> Known {
        match self.shared.lock().as_deref() {
            Ok(Some(Ok(ids))) if ids.contains(session_id) => Known::Yes,
            Ok(Some(Ok(_))) => Known::No,
            _ => Known::Unknown,
        }
    }
}

fn read_ids(cmd: &[String], root: &Path) -> Result<HashSet<String>, String> {
    let (program, args) = cmd.split_first().ok_or("empty kiro.cmd")?;
    let mut child = Command::new(program)
        .args(args)
        .args(["--list-sessions", "-f", "json"])
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("{program}: {e}"))?;
    let mut out = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        stdout
            .read_to_string(&mut out)
            .map_err(|e| format!("reading the list: {e}"))?;
    }
    let status = child.wait().map_err(|e| format!("{program}: {e}"))?;
    if !status.success() {
        return Err(format!("{program} --list-sessions: {status}"));
    }
    parse_ids(&out)
}

/// Session ids from the JSON `--list-sessions -f json` prints.
pub fn parse_ids(json: &str) -> Result<HashSet<String>, String> {
    let value: Value = serde_json::from_str(json).map_err(|e| format!("session list: {e}"))?;
    let groups = value.as_array().ok_or("session list: not a list")?;
    let ids = groups
        .iter()
        .filter_map(|g| g.get("sessions").and_then(Value::as_array))
        .flatten()
        .filter_map(|s| s.get("sessionId").and_then(Value::as_str))
        .map(str::to_string)
        .collect();
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_come_from_every_group() {
        let json = r#"[{"cwd":"/p","sessions":[{"sessionId":"sess_a","title":"x"},{"sessionId":"b"}]},
                      {"cwd":"/q","sessions":[{"sessionId":"c"}]}]"#;
        let ids = parse_ids(json).unwrap_or_default();
        assert_eq!(ids.len(), 3);
        assert!(ids.contains("sess_a") && ids.contains("c"));
    }

    #[test]
    fn bad_json_is_an_error_not_an_empty_list() {
        assert!(parse_ids("nope").is_err());
        assert!(parse_ids("{}").is_err());
    }

    #[test]
    fn an_unread_list_knows_nothing_a_read_one_answers() {
        assert_eq!(KiroSessionList::default().knows("x"), Known::Unknown);
        let list = KiroSessionList::with_ids(&["sess_a"]);
        assert!(list.is_ready());
        assert_eq!(list.knows("sess_a"), Known::Yes);
        assert_eq!(list.knows("sess_b"), Known::No);
    }
}
