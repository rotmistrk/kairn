//! The `:select` query language for CSV tables: SQL clause order with awk
//! expressions. See `tasks/013-csv-select-query.md`.

mod ast;
mod ctx;
mod error;
mod eval;
mod eval_ops;
mod exec;
mod funcs;
mod funcs_agg;
mod funcs_scalar;
mod funcs_text;
mod funcs_time;
mod item;
mod notes;
mod order_key;
mod out_row;
mod parse_atom;
mod parse_expr;
mod parse_item;
mod parse_query;
mod parsed_query;
mod parser;

mod regex_lit;
mod repl_part;
mod result;
mod scan;
mod stats;
mod subst;
mod unixt;
mod value;

pub use error::QueryError;
pub use result::QueryResult;

use parser::Parser;

/// Parse and run `text` over a table: `headers` (empty when there is no
/// header row), `ncols` columns, and `rows`.
pub fn run_query(
    text: &str,
    headers: &[String],
    ncols: usize,
    rows: &[Vec<String>],
) -> Result<QueryResult, QueryError> {
    let query = Parser::new(text, headers, ncols).query()?;
    exec::run(&query, rows)
}

#[cfg(test)]
mod tests;
