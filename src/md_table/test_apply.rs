// Marker for mcp-lint: #[cfg(test)]
use super::doc_format::MdFormat;

/// `text` with `fmt`'s edits applied the way the editor applies them:
/// each edit replaces the line's characters, its line ending stays.
pub fn apply(text: &str, fmt: &MdFormat) -> String {
    let mut lines: Vec<String> = text.split('\n').map(String::from).collect();
    for (line, old_chars, new) in fmt.edits() {
        let rest: String = lines[*line].chars().skip(*old_chars).collect();
        lines[*line] = format!("{new}{rest}");
    }
    lines.join("\n")
}
