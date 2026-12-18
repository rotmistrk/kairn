//! Order the slots of each row so arrows cross little: a few sweeps that
//! sort a row by the mean position of its neighbours in the row before.

use super::layered::Layered;

/// Sweeps down and up, each pair.
const SWEEPS: usize = 4;

/// Mean position (in its row) of the slots `slot` is joined to on the other side.
fn barycenter(layered: &Layered, pos: &[usize], slot: usize, from_above: bool) -> Option<f64> {
    let others: Vec<usize> = layered
        .segments
        .iter()
        .filter_map(|s| match from_above {
            true if s.lower == slot => Some(s.upper),
            false if s.upper == slot => Some(s.lower),
            _ => None,
        })
        .collect();
    if others.is_empty() {
        return None;
    }
    Some(others.iter().map(|o| pos[*o] as f64).sum::<f64>() / others.len() as f64)
}

/// Position of every slot in its row.
fn positions(layered: &Layered) -> Vec<usize> {
    let mut pos = vec![0; layered.slots.len()];
    for row in &layered.rows {
        for (i, s) in row.iter().enumerate() {
            pos[*s] = i;
        }
    }
    pos
}

/// Sort row `r` by barycenters; slots without neighbours keep their place.
fn sort_row(layered: &mut Layered, r: usize, from_above: bool) {
    let pos = positions(layered);
    let mut keyed: Vec<(f64, usize)> = layered.rows[r]
        .iter()
        .map(|&s| (barycenter(layered, &pos, s, from_above).unwrap_or(pos[s] as f64), s))
        .collect();
    keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
    layered.rows[r] = keyed.into_iter().map(|(_, s)| s).collect();
}

/// Reorder the rows of `layered` in place. Deterministic: same input, same order.
pub fn order(layered: &mut Layered) {
    let rows = layered.rows.len();
    for _ in 0..SWEEPS {
        for r in 1..rows {
            sort_row(layered, r, true);
        }
        for r in (0..rows.saturating_sub(1)).rev() {
            sort_row(layered, r, false);
        }
    }
}

#[cfg(test)]
#[path = "order_tests.rs"]
mod tests;
