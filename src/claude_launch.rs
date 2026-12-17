//! The command line of a Claude Code tab.

/// Options that already choose the conversation: kairn then adds none.
const SESSION_OPTIONS: [&str; 5] = ["--resume", "-r", "--continue", "-c", "--session-id"];

/// True when `args` pick a conversation themselves.
pub fn picks_session(args: &[&str]) -> bool {
    args.iter()
        .any(|a| SESSION_OPTIONS.contains(a) || a.starts_with("--resume=") || a.starts_with("--session-id="))
}

/// The arguments that tie the tab to a conversation: resume `resume` when
/// there is one, else start a conversation with the id `fresh`. None when
/// the user's own arguments choose.
pub fn session_args(extra: &[&str], resume: Option<&str>, fresh: &str) -> Vec<String> {
    if picks_session(extra) {
        return Vec::new();
    }
    match resume {
        Some(id) => vec!["--resume".to_string(), id.to_string()],
        None => vec!["--session-id".to_string(), fresh.to_string()],
    }
}

/// The session id the arguments give the conversation (`--resume ID`,
/// `--session-id ID`), if they name one.
pub fn session_in(args: &[String]) -> Option<&str> {
    let at = args.iter().position(|a| a == "--resume" || a == "--session-id")?;
    args.get(at + 1).map(String::as_str)
}

/// Command line: the base command, kairn's files, the conversation, the tab
/// name as Claude's session name, then the user's own arguments.
pub fn build_argv(base: &[String], files: &[String], session: &[String], name: &str, extra: &[&str]) -> Vec<String> {
    let mut argv = base.to_vec();
    argv.extend(files.iter().cloned());
    argv.extend(session.iter().cloned());
    if !extra.iter().any(|a| matches!(*a, "-n" | "--name")) {
        argv.push("--name".to_string());
        argv.push(name.to_string());
    }
    argv.extend(extra.iter().map(|a| a.to_string()));
    argv
}

#[cfg(test)]
#[path = "claude_launch_tests.rs"]
mod tests;
