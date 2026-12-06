//! One key label of the status bar, written out in each of its forms.

use super::verbosity::LabelForm;

/// A label ("~F1~:Help", `~` marks the highlight) in its long, short and
/// keys-only forms, and its priority: when the bar is narrow, lower
/// priorities step down (then hide) first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusItem {
    /// Indexed by `LabelForm` (expanded, compact, abbr).
    forms: [String; 3],
    priority: i32,
}

impl StatusItem {
    /// `text` in every form (`with_form` sets the others).
    pub fn new(text: String, priority: i32) -> Self {
        Self {
            forms: [text.clone(), text.clone(), text],
            priority,
        }
    }

    pub fn with_form(mut self, form: LabelForm, text: String) -> Self {
        self.forms[index(form)] = text;
        self
    }

    /// The long form.
    pub fn text(&self) -> &str {
        self.text_in(LabelForm::Expanded)
    }

    pub fn text_in(&self, form: LabelForm) -> &str {
        &self.forms[index(form)]
    }

    pub fn priority(&self) -> i32 {
        self.priority
    }
}

fn index(form: LabelForm) -> usize {
    match form {
        LabelForm::Expanded => 0,
        LabelForm::Compact => 1,
        LabelForm::Abbr => 2,
    }
}
