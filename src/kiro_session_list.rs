//! The project's Kiro sessions, asked once in the background (`kiro-cli chat
//! --list-sessions -f json` takes over a second), so a restored tab whose
//! session was deleted starts fresh instead of failing.

use std::env;
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::Value;

use crate::kiro_session_info::KiroSessionInfo;

/// What the list says about one session id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Known {
    Yes,
    No,
    /// The list is not in yet, or could not be read.
    Unknown,
}

/// `None` until the list was read once; then the sessions, or why there are none.
type Shared = Arc<Mutex<Option<Result<Vec<KiroSessionInfo>, String>>>>;

/// The sessions Kiro has for the project directory. Clones share the list.
#[derive(Debug, Clone, Default)]
pub struct KiroSessionList {
    shared: Shared,
}

impl KiroSessionList {
    /// Read the list (again) with `kiro_cmd` (e.g. `kiro-cli chat`) in `root`,
    /// in the background. The old list stays until the new one is in. In
    /// tests (`KAIRN_TEST`) nothing is run.
    pub fn refresh(&self, kiro_cmd: &[String], root: &Path) {
        if env::var("KAIRN_TEST").is_ok() || kiro_cmd.is_empty() {
            return;
        }
        let shared = Arc::clone(&self.shared);
        let cmd = kiro_cmd.to_vec();
        let root = root.to_path_buf();
        thread::spawn(move || {
            let result = read_sessions(&cmd, &root);
            if let Err(e) = &result {
                log::warn!("kiro sessions: {e}");
            }
            if let Ok(mut guard) = shared.lock() {
                *guard = Some(result);
            }
        });
    }

    /// A list that is already in (tests).
    pub fn with_sessions(sessions: Vec<KiroSessionInfo>) -> Self {
        let list = Self::default();
        if let Ok(mut guard) = list.shared.lock() {
            *guard = Some(Ok(sessions));
        }
        list
    }

    /// A list of these ids (tests).
    pub fn with_ids(ids: &[&str]) -> Self {
        Self::with_sessions(ids.iter().map(|id| KiroSessionInfo::new(id, "", "")).collect())
    }

    /// True once the list is in (read or failed).
    pub fn is_ready(&self) -> bool {
        self.shared.lock().is_ok_and(|g| g.is_some())
    }

    /// Visit the sessions, newest first; stop when `visitor` returns false.
    pub fn visit(&self, visitor: &mut dyn FnMut(&KiroSessionInfo) -> bool) {
        let Ok(guard) = self.shared.lock() else {
            return;
        };
        let Some(Ok(list)) = guard.as_ref() else {
            return;
        };
        let mut newest: Vec<&KiroSessionInfo> = list.iter().collect();
        newest.sort_by(|a, b| b.updated.cmp(&a.updated));
        for s in newest {
            if !visitor(s) {
                return;
            }
        }
    }

    pub fn knows(&self, session_id: &str) -> Known {
        match self.shared.lock().as_deref() {
            Ok(Some(Ok(list))) if list.iter().any(|s| s.id == session_id) => Known::Yes,
            Ok(Some(Ok(_))) => Known::No,
            _ => Known::Unknown,
        }
    }
}

fn read_sessions(cmd: &[String], root: &Path) -> Result<Vec<KiroSessionInfo>, String> {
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
    parse_sessions(&out)
}

/// The sessions in the JSON `--list-sessions -f json` prints.
pub fn parse_sessions(json: &str) -> Result<Vec<KiroSessionInfo>, String> {
    let value: Value = serde_json::from_str(json).map_err(|e| format!("session list: {e}"))?;
    let groups = value.as_array().ok_or("session list: not a list")?;
    let text = |s: &Value, key: &str| s.get(key).and_then(Value::as_str).unwrap_or("").to_string();
    let sessions = groups
        .iter()
        .filter_map(|g| g.get("sessions").and_then(Value::as_array))
        .flatten()
        .filter(|s| s.get("sessionId").and_then(Value::as_str).is_some())
        .map(|s| KiroSessionInfo {
            id: text(s, "sessionId"),
            title: text(s, "title"),
            updated: text(s, "updatedAt"),
        })
        .collect();
    Ok(sessions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sessions_come_from_every_group_with_title_and_time() {
        let json = concat!(
            r#"[{"cwd":"/p","sessions":[{"sessionId":"sess_a","title":"x","updatedAt":"2026-12-15T02:00:00Z"},"#,
            r#"{"sessionId":"b"}]},{"cwd":"/q","sessions":[{"sessionId":"c"},{"title":"no id"}]}]"#
        );
        let sessions = parse_sessions(json).unwrap_or_default();
        assert_eq!(sessions.len(), 3);
        assert_eq!(sessions[0], KiroSessionInfo::new("sess_a", "x", "2026-12-15T02:00:00Z"));
    }

    #[test]
    fn visit_goes_newest_first_and_stops_when_asked() {
        let list = KiroSessionList::with_sessions(vec![
            KiroSessionInfo::new("old", "", "2026-01-01T00:00:00Z"),
            KiroSessionInfo::new("new", "", "2026-12-01T00:00:00Z"),
        ]);
        let mut seen = Vec::new();
        list.visit(&mut |s| {
            seen.push(s.id().to_string());
            false
        });
        assert_eq!(seen, ["new"]);
    }

    #[test]
    fn bad_json_is_an_error_not_an_empty_list() {
        assert!(parse_sessions("nope").is_err());
        assert!(parse_sessions("{}").is_err());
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
