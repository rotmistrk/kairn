//! `Note over A,B: text`, `Note left of A: text`, `Note right of A: text`.

use super::model::{Event, SequenceModel};
use super::note::{Note, NotePlace};
use crate::diagram::parsed::Parsed;
use crate::diagram::span::TokenRole;

/// Read a note line; false when the line is not a note.
pub(super) fn parse_note(out: &mut Parsed<SequenceModel>, n: usize, indent: usize, line: &str) -> bool {
    let Some(rest) = line.strip_prefix("Note ") else {
        return false;
    };
    out.span(n, (indent, indent + 4), TokenRole::Keyword);
    let end = indent + line.chars().count();
    let Some((head, text)) = rest.split_once(':') else {
        out.error(n, (indent, end), "a note needs `: text`");
        return true;
    };
    let head = head.trim();
    let place = if let Some(names) = head.strip_prefix("over ") {
        over(out, names)
    } else if let Some(name) = head.strip_prefix("left of ") {
        Some(NotePlace::LeftOf(out.model.ensure(name.trim())))
    } else {
        head.strip_prefix("right of ")
            .map(|name| NotePlace::RightOf(out.model.ensure(name.trim())))
    };
    match place {
        Some(place) => {
            let text = text.trim();
            out.span(n, (end - text.chars().count(), end), TokenRole::Label);
            out.model.push(Event::Note(Note::new(place, text)));
        }
        None => out.error(n, (indent, end), "expected `over A,B`, `left of A` or `right of A`"),
    }
    true
}

fn over(out: &mut Parsed<SequenceModel>, names: &str) -> Option<NotePlace> {
    let mut ids = names.split(',').map(str::trim).filter(|s| !s.is_empty());
    let first = out.model.ensure(ids.next()?);
    let last = ids.next().map_or(first, |id| out.model.ensure(id));
    Some(NotePlace::Over(first.min(last), first.max(last)))
}
