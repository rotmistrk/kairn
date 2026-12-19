//! Finding the diagram blocks in Markdown text: fenced code blocks whose
//! first line names a diagram kind kairn can draw.

/// What a block holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// ```` ```mermaid ```` starting with `sequenceDiagram`.
    Sequence,
    /// ```` ```mermaid ```` starting with `flowchart` or `graph`.
    Flow,
    /// ```` ```mermaid ```` starting with `erDiagram`.
    Er,
    /// ```` ```mermaid ```` starting with `classDiagram`.
    Class,
    /// ```` ```deps ```` (make-like rules); `deps lr` asks for left to right.
    Deps { left_to_right: bool },
}

/// A diagram block: the fence lines and what is drawn from the lines between.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block {
    open: usize,
    close: usize,
    kind: Kind,
}

impl Block {
    pub fn new(open: usize, close: usize, kind: Kind) -> Self {
        Self { open, close, kind }
    }

    /// Line of the opening fence.
    pub fn open(&self) -> usize {
        self.open
    }

    /// Line of the closing fence.
    pub fn close(&self) -> usize {
        self.close
    }

    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// True when `line` is one of the block's lines, fences included.
    pub fn contains(&self, line: usize) -> bool {
        (self.open..=self.close).contains(&line)
    }
}

/// A fence line: how many backticks it has (at least three) and its info
/// string (`mermaid` in ```` ```mermaid ````).
fn fence(line: &str) -> Option<(usize, &str)> {
    let line = line.trim_start();
    let ticks = line.chars().take_while(|c| *c == '`').count();
    (ticks >= 3).then(|| (ticks, line[ticks..].trim()))
}

/// The kind of block whose info string is `info` and body starts with `first`.
fn kind_of(info: &str, first: &str) -> Option<Kind> {
    let mut words = info.split_whitespace();
    match (words.next(), first) {
        (Some("mermaid"), "sequenceDiagram") => Some(Kind::Sequence),
        (Some("mermaid"), f) if is_flowchart(f) => Some(Kind::Flow),
        (Some("mermaid"), "erDiagram") => Some(Kind::Er),
        (Some("mermaid"), "classDiagram") => Some(Kind::Class),
        (Some("deps"), _) => Some(Kind::Deps {
            left_to_right: words.any(|w| w == "lr"),
        }),
        _ => None,
    }
}

/// `flowchart TD`, `graph LR;`, `flowchart`.
fn is_flowchart(first: &str) -> bool {
    let word = first.split_whitespace().next().unwrap_or("").trim_end_matches(';');
    word == "flowchart" || word == "graph"
}

/// The first line of a block body that is not blank or a `%%` comment.
fn first_content<'a>(lines: &[&'a str]) -> &'a str {
    lines
        .iter()
        .map(|l| l.trim())
        .find(|l| !l.is_empty() && !l.starts_with("%%"))
        .unwrap_or("")
}

/// Every drawable block of `text`, in order. A fence that is never closed
/// makes no block (the text is still being typed).
pub fn find_blocks(text: &str) -> Vec<Block> {
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks = Vec::new();
    let mut at = 0;
    while at < lines.len() {
        let Some((ticks, info)) = fence(lines[at]) else {
            at += 1;
            continue;
        };
        // A closing fence has no info string and at least as many backticks.
        let closes = |l: &&str| fence(l).is_some_and(|(n, i)| i.is_empty() && n >= ticks);
        let Some(len) = lines[at + 1..].iter().position(closes) else {
            break;
        };
        let close = at + 1 + len;
        if let Some(kind) = kind_of(info, first_content(&lines[at + 1..close])) {
            blocks.push(Block::new(at, close, kind));
        }
        at = close + 1;
    }
    blocks
}

#[cfg(test)]
#[path = "fence_tests.rs"]
mod tests;
