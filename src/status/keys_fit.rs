//! Fitting the key labels into the width the status bar gives them.
//!
//! The bar's labels: the lowest priorities hide first. An opened menu:
//! the labels go on pages, "+N…" says how many more there are, and the
//! paging key (or `statusbar paging -every`) shows the next page.

use std::cmp::Reverse;

use super::markup::plain_width;
use crate::keymap::{StatusItem, StatusLine};

/// Columns between two labels.
const GAP: usize = 2;

/// Columns kept for the "+N…" of a page that is not the last.
const MORE_WIDTH: usize = 5;

/// Everything, as wide as it is (the item's natural width).
pub fn full_text(line: &StatusLine) -> String {
    let mut parts: Vec<&str> = line.header().into_iter().collect();
    parts.extend(line.items().iter().map(StatusItem::text));
    parts.join(&" ".repeat(GAP))
}

/// What fits in `width` columns; `page` of a menu (it wraps around).
pub fn fit(line: &StatusLine, width: usize, page: usize) -> String {
    if line.is_menu() {
        fit_menu(line, width, page)
    } else {
        fit_bar(line.items(), width)
    }
}

/// The highest priorities that fit, in their order.
fn fit_bar(items: &[StatusItem], width: usize) -> String {
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by_key(|&i| Reverse(items[i].priority()));
    let mut keep = vec![false; items.len()];
    let mut used = 0;
    for i in order {
        let w = plain_width(items[i].text())
            + if used == 0 {
                0
            } else {
                GAP
            };
        if used + w <= width {
            used += w;
            keep[i] = true;
        }
    }
    let kept: Vec<&str> = items
        .iter()
        .zip(keep)
        .filter_map(|(item, k)| k.then_some(item.text()))
        .collect();
    kept.join(&" ".repeat(GAP))
}

fn fit_menu(line: &StatusLine, width: usize, page: usize) -> String {
    let pages = pages(line, width);
    let count = pages.len().max(1);
    let index = page % count;
    let Some(shown) = pages.get(index) else {
        return line.header().unwrap_or_default().to_string();
    };
    let mut parts: Vec<String> = line.header().map(str::to_string).into_iter().collect();
    parts.extend(shown.iter().map(|i| i.text().to_string()));
    let after: usize = pages.iter().skip(index + 1).map(Vec::len).sum();
    let before: usize = pages.iter().take(index).map(Vec::len).sum();
    if after + before > 0 {
        parts.push(format!("+{}…", after + before));
    }
    parts.join(&" ".repeat(GAP))
}

/// The items, split into pages that fit after the header.
fn pages(line: &StatusLine, width: usize) -> Vec<Vec<&StatusItem>> {
    let header = line.header().map_or(0, |h| plain_width(h) + GAP);
    let room = width.saturating_sub(header);
    let all = line.items();
    let mut pages = Vec::new();
    let mut start = 0;
    while start < all.len() {
        let rest = &all[start..];
        let take = page_len(rest, room).max(1);
        pages.push(rest.iter().take(take).collect());
        start += take;
    }
    pages
}

/// How many of `items` go on a page of `room` columns: all of them when
/// they fit, else as many as fit beside the "+N…".
fn page_len(items: &[StatusItem], room: usize) -> usize {
    let widths: Vec<usize> = items.iter().map(|i| plain_width(i.text())).collect();
    let total: usize = widths.iter().sum::<usize>() + GAP * widths.len().saturating_sub(1);
    if total <= room {
        return items.len();
    }
    let room = room.saturating_sub(MORE_WIDTH + GAP);
    let mut used = 0;
    for (n, w) in widths.iter().enumerate() {
        let w = w + if n == 0 {
            0
        } else {
            GAP
        };
        if used + w > room {
            return n;
        }
        used += w;
    }
    items.len()
}
