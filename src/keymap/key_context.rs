//! `KeyContext` — what the key dispatcher is doing now: which view classes
//! are active (innermost last) and which sequence is half typed.

use std::time::Instant;

use txv_core::prelude::KeyEvent;

/// The dispatcher's state, read by the status bar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyContext {
    /// Classes of the focused view, outermost first (`editor.normal`,
    /// then `md-table.normal` inside a table). `global` is always active.
    view_classes: Vec<String>,
    /// The class a sequence is being typed in, and its keys so far.
    pending: Option<(String, Vec<KeyEvent>)>,
    /// Page of an opened menu that the status bar shows (paging).
    page: usize,
    /// When the last key was pressed (idle hooks); None: none yet.
    last_key: Option<Instant>,
}

impl KeyContext {
    /// A key was pressed now.
    pub fn touch_key(&mut self) {
        self.last_key = Some(Instant::now());
    }

    pub fn last_key(&self) -> Option<Instant> {
        self.last_key
    }

    pub fn view_classes(&self) -> &[String] {
        &self.view_classes
    }

    /// The focused view's classes (it got the focus, or its mode changed).
    pub fn set_view_classes(&mut self, classes: &[&str]) {
        self.view_classes = classes.iter().map(|c| c.to_string()).collect();
    }

    /// A view lost the focus: forget its classes if they are still shown.
    pub fn clear_view_classes(&mut self, classes: &[&str]) {
        let same = self.view_classes.iter().map(String::as_str).eq(classes.iter().copied());
        if same {
            self.view_classes.clear();
        }
    }

    pub fn pending(&self) -> Option<(&str, &[KeyEvent])> {
        self.pending.as_ref().map(|(c, k)| (c.as_str(), k.as_slice()))
    }

    /// The keys of a sequence typed so far in `class` (empty: none).
    pub fn set_pending(&mut self, class: &str, keys: &[KeyEvent]) {
        let next = (!keys.is_empty()).then(|| (class.to_string(), keys.to_vec()));
        if next.is_none() && self.pending.as_ref().is_some_and(|(c, _)| c != class) {
            return;
        }
        if next != self.pending {
            self.page = 0;
        }
        self.pending = next;
    }

    pub fn page(&self) -> usize {
        self.page
    }

    /// Show the next page of an opened menu.
    pub fn next_page(&mut self) {
        self.page += 1;
    }

    pub fn first_page(&mut self) {
        self.page = 0;
    }
}
