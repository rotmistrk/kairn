//! Markdown documents with diagram blocks.
#![allow(dead_code)]

/// Title (line 1), one small swim-lane block (lines 2-6), a closing line (7).
pub const SMALL: &str = "\
# Title
```mermaid
sequenceDiagram
A->>B: hi
B-->>A: yo
```
after the diagram
";

/// Line number (1-based) of the opening fence in [`SMALL`].
pub const SMALL_OPEN: usize = 2;
/// Line number (1-based) of the closing fence in [`SMALL`].
pub const SMALL_CLOSE: usize = 6;

/// A block with `messages` messages: a picture of `2 * messages + 8` rows.
pub fn tall(messages: usize) -> String {
    let mut doc = String::from("top\n```mermaid\nsequenceDiagram\n");
    for i in 0..messages {
        doc.push_str(&format!("A->>B: m{i}\n"));
    }
    doc.push_str("```\nbottom\n");
    doc
}

/// Line number (1-based) of the closing fence in [`tall`]`(messages)`.
pub fn tall_close(messages: usize) -> usize {
    4 + messages
}
