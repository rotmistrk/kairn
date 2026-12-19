//! Read an arrow: solid `-->`, dotted `-.->`, thick `==>`, without a head
//! (`---`, `-.-`, `===`), with text inside (`-- yes -->`) or after (`-->|yes|`).

use super::cursor::Cursor;
use super::link::Link;
use crate::diagram::graph::edge::LineStyle;
use crate::diagram::graph::mark::Mark;

/// The arrow at the cursor; `None` (cursor not moved) when there is none.
pub fn parse_link(cur: &mut Cursor) -> Option<Link> {
    let mut probe = cur.clone();
    probe.skip_spaces();
    let start = probe.col();
    let rest = probe.rest();
    let (len, style, mark, inner) = dotted(&rest).or_else(|| thick(&rest)).or_else(|| solid(&rest))?;
    probe.advance(len);
    let mut label = inner;
    let after = probe.clone();
    probe.skip_spaces();
    let piped = probe.eat("|").then(|| probe.take_while(|c| c != '|'));
    match piped {
        Some(text) if probe.eat("|") => label = text.trim().to_string(),
        _ => probe = after,
    }
    let end = probe.col();
    *cur = probe;
    Some(Link {
        style,
        mark,
        label,
        cols: (start, end),
    })
}

/// What an arrow text is: (characters it takes, style, end mark, inner text).
type Read = (usize, LineStyle, Mark, String);

/// The arrow mark for a head (`>` or none).
fn head_mark(head: bool) -> Mark {
    if head {
        Mark::Arrow
    } else {
        Mark::None
    }
}

/// `-.->`, `-.-`, `-. text .->`.
fn dotted(rest: &str) -> Option<Read> {
    let body = rest.strip_prefix("-.")?;
    if let Some(tail) = body.strip_prefix('-') {
        let head = tail.starts_with('>');
        return Some((3 + usize::from(head), LineStyle::Dotted, head_mark(head), String::new()));
    }
    let close = body.find(".-")?;
    let text = body[..close].trim().to_string();
    let after = &body[close + 2..];
    let head = after.starts_with('>');
    let len = 2 + body[..close].chars().count() + 2 + usize::from(head);
    Some((len, LineStyle::Dotted, head_mark(head), text))
}

/// `==>`, `===`, `== text ==>`.
fn thick(rest: &str) -> Option<Read> {
    let body = rest.strip_prefix("==")?;
    let run = body.chars().take_while(|c| *c == '=').count();
    if run > 0 || body.starts_with('>') {
        let head = body[run..].starts_with('>');
        return Some((
            2 + run + usize::from(head),
            LineStyle::Thick,
            head_mark(head),
            String::new(),
        ));
    }
    let close = body.find("==")?;
    let text = body[..close].trim().to_string();
    let head = body[close + 2..].starts_with('>');
    let len = 2 + body[..close].chars().count() + 2 + usize::from(head);
    Some((len, LineStyle::Thick, head_mark(head), text))
}

/// `-->`, `---`, `--x`, `--o`, longer dashes, `-- text -->`.
fn solid(rest: &str) -> Option<Read> {
    let run = rest.chars().take_while(|c| *c == '-').count();
    if run < 2 {
        return None;
    }
    let next = rest[run..].chars().next();
    let mark = match next {
        Some('>') => Some(Mark::Arrow),
        Some('x') => Some(Mark::Cross),
        Some('o') => Some(Mark::Circle),
        _ => None,
    };
    if let Some(mark) = mark {
        return Some((run + 1, LineStyle::Solid, mark, String::new()));
    }
    if run >= 3 {
        return Some((run, LineStyle::Solid, Mark::None, String::new()));
    }
    // `-- text -->`: text up to the closing dashes.
    let body = &rest[2..];
    let close = body.find("--")?;
    let text = body[..close].trim().to_string();
    let tail = &body[close..];
    let dashes = tail.chars().take_while(|c| *c == '-').count();
    let head = tail[dashes..].starts_with('>');
    let len = 2 + body[..close].chars().count() + dashes + usize::from(head);
    Some((len, LineStyle::Solid, head_mark(head), text))
}

#[cfg(test)]
#[path = "parse_link_tests.rs"]
mod tests;
