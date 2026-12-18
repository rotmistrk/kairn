//! A lane of a sequence diagram.

/// A participant: `id` is how messages name it, `label` what the box shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Participant {
    id: String,
    label: String,
    actor: bool,
}

impl Participant {
    pub fn new(id: &str, label: &str, actor: bool) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            actor,
        }
    }

    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn label(&self) -> &str {
        &self.label
    }
    pub fn is_actor(&self) -> bool {
        self.actor
    }

    pub(crate) fn set_label(&mut self, label: &str, actor: bool) {
        self.label = label.to_string();
        self.actor = actor;
    }
}
