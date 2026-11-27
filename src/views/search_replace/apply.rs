//! Applying a replacement to the file on disk, one matched line at a time.

use std::fs;

use regex::Regex;
use txv_core::message::Message;

use super::{ReplaceMatch, SearchReplaceView};

impl SearchReplaceView {
    pub(super) fn apply_current(&mut self) {
        let cursor = self.cursor;
        self.apply_at(cursor);
        self.advance_cursor();
    }

    pub(super) fn apply_all(&mut self) {
        for idx in 0..self.matches.len() {
            self.apply_at(idx);
        }
    }

    /// Rewrite the matched line in its file; report failures in the status bar.
    fn apply_at(&mut self, idx: usize) {
        let Some(m) = self.matches.get_mut(idx) else {
            return;
        };
        if m.2 {
            return;
        }
        if let Err(e) = apply_replacement(m, &self.re, &self.replacement) {
            let msg = Message::error("replace", e);
            self.state
                .put_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
        }
    }
}

fn apply_replacement(m: &mut ReplaceMatch, re: &Regex, replacement: &str) -> Result<(), String> {
    let path = &m.0.path;
    let content = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let new_content = replace_line(&content, m.0.line as usize, re, replacement)
        .ok_or_else(|| format!("{}: line {} no longer exists", path.display(), m.0.line + 1))?;
    fs::write(path, new_content).map_err(|e| format!("{}: {e}", path.display()))?;
    m.2 = true;
    Ok(())
}

/// `content` with every match of `re` on line `line_idx` replaced. Other
/// lines, line endings (LF or CRLF) and the final newline are kept as they are.
pub(super) fn replace_line(content: &str, line_idx: usize, re: &Regex, replacement: &str) -> Option<String> {
    let mut out = String::with_capacity(content.len());
    let mut found = false;
    for (idx, line) in content.split_inclusive('\n').enumerate() {
        if idx != line_idx {
            out.push_str(line);
            continue;
        }
        let body = line.trim_end_matches(['\n', '\r']);
        out.push_str(&re.replace_all(body, replacement));
        out.push_str(&line[body.len()..]);
        found = true;
    }
    found.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn re(p: &str) -> Regex {
        Regex::new(p).unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn replaces_only_the_given_line() {
        let src = "let a = old;\nlet b = old;\nlet c = old;\n";
        let out = replace_line(src, 1, &re("old"), "new");
        assert_eq!(out.as_deref(), Some("let a = old;\nlet b = new;\nlet c = old;\n"));
    }

    #[test]
    fn keeps_crlf_and_missing_final_newline() {
        let src = "first old\r\nsecond old";
        assert_eq!(
            replace_line(src, 0, &re("old"), "new").as_deref(),
            Some("first new\r\nsecond old")
        );
        assert_eq!(
            replace_line(src, 1, &re("old"), "new").as_deref(),
            Some("first old\r\nsecond new")
        );
    }

    #[test]
    fn capture_groups_in_replacement() {
        let out = replace_line("call(foo, bar)\n", 0, &re(r"(\w+), (\w+)"), "$2, $1");
        assert_eq!(out.as_deref(), Some("call(bar, foo)\n"));
    }

    #[test]
    fn line_past_end_is_reported() {
        assert_eq!(replace_line("one\n", 3, &re("one"), "two"), None);
    }
}
