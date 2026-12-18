//! The sequence diagram the parser understood.

use super::message::Message;
use super::note::Note;
use super::participant::Participant;

/// One row of the diagram, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Message(Message),
    Note(Note),
}

/// Lanes and what happens between them.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SequenceModel {
    participants: Vec<Participant>,
    events: Vec<Event>,
}

impl SequenceModel {
    pub fn participants(&self) -> &[Participant] {
        &self.participants
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// The lane with id `id`.
    pub fn index_of(&self, id: &str) -> Option<usize> {
        self.participants.iter().position(|p| p.id() == id)
    }

    /// The lane with id `id`, added (labelled with the id) when it is new.
    pub fn ensure(&mut self, id: &str) -> usize {
        match self.index_of(id) {
            Some(i) => i,
            None => {
                self.participants.push(Participant::new(id, id, false));
                self.participants.len() - 1
            }
        }
    }

    /// Declare a lane: a later declaration of a known id sets its label.
    pub fn declare(&mut self, id: &str, label: &str, actor: bool) {
        let at = self.ensure(id);
        self.participants[at].set_label(label, actor);
    }

    pub fn push(&mut self, event: Event) {
        self.events.push(event);
    }
}
