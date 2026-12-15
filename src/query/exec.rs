//! Running a query over rows: filter, group, evaluate, sort, limit.

use std::collections::HashMap;

use super::ast::Expr;
use super::ctx::{Ctx, Row};
use super::error::{QResult, QueryError};
use super::eval::{eval, eval_text, eval_truthy};
use super::notes::Notes;
use super::order_key::{OrderBy, OrderKey};
use super::out_row::OutRow;
use super::parsed_query::Query;
use super::result::QueryResult;
use super::value::Value;

/// Run `query` over `rows`.
pub fn run(query: &Query, rows: &[Row]) -> QResult<QueryResult> {
    let notes = Notes::default();
    let kept = filter(query, rows, &notes)?;
    let mut out = if query.is_grouped() {
        grouped(query, kept, &notes)?
    } else {
        plain(query, &kept, &notes)?
    };
    let descending: Vec<bool> = query.order.iter().map(OrderKey::descending).collect();
    out.sort_by(|a, b| a.compare(b, &descending));
    if let Some(limit) = query.limit {
        out.truncate(limit);
    }
    let headers = query.items.iter().map(|i| i.name().to_string()).collect();
    let rows = out
        .into_iter()
        .map(|r| r.cells.iter().map(Value::text).collect())
        .collect();
    Ok(QueryResult::new(headers, rows, notes.bad_times()))
}

fn filter<'a>(query: &Query, rows: &'a [Row], notes: &Notes) -> QResult<Vec<&'a Row>> {
    let Some(test) = &query.filter else {
        return Ok(rows.iter().collect());
    };
    let mut kept = Vec::new();
    for row in rows {
        if eval_truthy(test, &Ctx::of_row(row, notes))? {
            kept.push(row);
        }
    }
    Ok(kept)
}

fn plain(query: &Query, rows: &[&Row], notes: &Notes) -> QResult<Vec<OutRow>> {
    rows.iter()
        .map(|row| out_row(query, &Ctx::of_row(row, notes)))
        .collect()
}

/// Evaluate the select items and the order keys in `ctx`.
fn out_row(query: &Query, ctx: &Ctx) -> QResult<OutRow> {
    let cells = query
        .items
        .iter()
        .map(|item| eval(item.expr(), ctx))
        .collect::<QResult<Vec<_>>>()?;
    let mut keys = Vec::new();
    for key in &query.order {
        keys.push(match key.by() {
            OrderBy::Output(i) => cells.get(*i).cloned().ok_or_else(|| {
                QueryError::new(0, format!("order by {}: the query has {} columns", i + 1, cells.len()))
            })?,
            OrderBy::Expr(e) => eval(e, ctx)?,
        });
    }
    Ok(OutRow { cells, keys })
}

fn grouped(query: &Query, rows: Vec<&Row>, notes: &Notes) -> QResult<Vec<OutRow>> {
    let rows = presort(query, rows, notes)?;
    let key_exprs = group_keys(query);
    let mut index: HashMap<Vec<String>, usize> = HashMap::new();
    let mut groups: Vec<Vec<&Row>> = Vec::new();
    for row in rows {
        let mut key = Vec::new();
        for expr in &key_exprs {
            key.push(eval_text(expr, &Ctx::of_row(row, notes))?);
        }
        let slot = *index.entry(key).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[slot].push(row);
    }
    if groups.is_empty() && key_exprs.is_empty() {
        groups.push(Vec::new());
    }
    groups
        .iter()
        .map(|g| out_row(query, &Ctx::of_group(g, notes)))
        .collect()
}

/// The group key: `group by`, else the select items that do not aggregate.
fn group_keys(query: &Query) -> Vec<Expr> {
    if !query.group_by.is_empty() {
        return query.group_by.clone();
    }
    let plain = query.items.iter().filter(|i| !i.expr().has_aggregate());
    plain.map(|i| i.expr().clone()).collect()
}

/// Sort input rows by the row-level order keys, so `first` and `last` see
/// them in that order.
fn presort<'a>(query: &Query, rows: Vec<&'a Row>, notes: &Notes) -> QResult<Vec<&'a Row>> {
    let keys: Vec<(&Expr, bool)> = query
        .order
        .iter()
        .filter_map(|k| match k.by() {
            OrderBy::Expr(e) if !e.has_aggregate() => Some((e, k.descending())),
            _ => None,
        })
        .collect();
    if keys.is_empty() {
        return Ok(rows);
    }
    let mut keyed = Vec::new();
    for row in &rows {
        let ctx = Ctx::of_row(row, notes);
        let values = keys.iter().map(|(e, _)| eval(e, &ctx)).collect::<QResult<Vec<_>>>()?;
        keyed.push(OutRow {
            cells: Vec::new(),
            keys: values,
        });
    }
    let descending: Vec<bool> = keys.iter().map(|(_, d)| *d).collect();
    let mut order: Vec<usize> = (0..rows.len()).collect();
    order.sort_by(|a, b| keyed[*a].compare(&keyed[*b], &descending));
    Ok(order.into_iter().map(|i| rows[i]).collect())
}
