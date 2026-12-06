//! Fitting the bar's labels into a width: with `statusbar verbosity auto`
//! the lowest priority label steps down first (long → short → keys
//! only), and a label is hidden only when every label is keys only. A
//! fixed verbosity shows every label in that form and only hides.

use std::cmp::Reverse;

use super::markup::plain_width;
use crate::keymap::{LabelForm, StatusItem, Verbosity};

/// Columns between two labels.
pub const GAP: usize = 2;

/// The labels that fit in `width`, in their order.
pub fn fit_bar(items: &[StatusItem], width: usize, verbosity: Verbosity) -> String {
    let mut forms: Vec<Option<LabelForm>> = vec![Some(verbosity.start()); items.len()];
    let order = lowest_first(items);
    while used(items, &forms) > width {
        let shortened = verbosity.steps_down() && step_down(&order, &mut forms);
        if !shortened && !hide(&order, &mut forms) {
            break;
        }
    }
    joined(items, &forms)
}

/// Item indices, lowest priority first; of equal ones the later first.
fn lowest_first(items: &[StatusItem]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_key(|&i| (items.get(i).map_or(0, StatusItem::priority), Reverse(i)));
    order
}

/// Shorten the first label (in `order`) that can still shorten.
fn step_down(order: &[usize], forms: &mut [Option<LabelForm>]) -> bool {
    for &i in order {
        let Some(slot) = forms.get_mut(i) else {
            continue;
        };
        if let Some(shorter) = slot.and_then(LabelForm::shorter) {
            *slot = Some(shorter);
            return true;
        }
    }
    false
}

/// Hide the first label (in `order`) still shown.
fn hide(order: &[usize], forms: &mut [Option<LabelForm>]) -> bool {
    for &i in order {
        if let Some(slot) = forms.get_mut(i).filter(|f| f.is_some()) {
            *slot = None;
            return true;
        }
    }
    false
}

fn shown<'a>(items: &'a [StatusItem], forms: &'a [Option<LabelForm>]) -> impl Iterator<Item = &'a str> {
    items
        .iter()
        .zip(forms)
        .filter_map(|(item, form)| form.map(|f| item.text_in(f)))
}

fn used(items: &[StatusItem], forms: &[Option<LabelForm>]) -> usize {
    let widths: Vec<usize> = shown(items, forms).map(plain_width).collect();
    widths.iter().sum::<usize>() + GAP * widths.len().saturating_sub(1)
}

fn joined(items: &[StatusItem], forms: &[Option<LabelForm>]) -> String {
    shown(items, forms).collect::<Vec<_>>().join(&" ".repeat(GAP))
}
