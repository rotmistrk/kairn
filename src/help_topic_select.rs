//! Help topic: the `:select` query language for CSV/TSV tables.

pub(crate) fn help_select() -> String {
    let mut s = help_select_syntax().to_string();
    s.push_str(help_select_functions());
    s
}

fn help_select_syntax() -> &'static str {
    "\
─── :select — query a CSV/TSV table ───────────────
  :select ITEMS [where EXPR] [group by EXPRS]
          [order by KEYS] [limit N]
  :noselect  or  :select *     Back to the whole table

The result replaces the table (title query:FILE), read-only.
Sort (s) and filter (f) keys work on it. Each :select runs on
the whole table, not on the previous result.
:w FILE writes the result (or, with no query, the table) to FILE;
:w! FILE replaces an existing file. .tsv gets tabs, .csv commas.
Up/Down in the command line recall earlier queries.
An error names where it is: (query col 6, command col 13).

Columns:   $3  $name  ${any header text}   $4..7 (a range)
Literals:  12  1.5  \"text\" (\\\" \\\\ \\n \\t)  /re/ims  s/re/repl/gims
Operators: + - * / % ^   == != < <= > >=   && || !
           x ~ /re/   x !~ /re/   x ~ s/re/repl/
Numbers compare as numbers, anything else as text. An empty
cell stays empty in arithmetic and is never < or >.

"
}

fn help_select_functions() -> &'static str {
    "\
Aggregates (rows are grouped by the other select items, or by
group by):
  count() count(e) min max sum avg median p(N, e)
  first(e) last(e) any(e)    first(3, e) makes first.1 .. first.3
  first/last follow the row-level order by keys.
Scalar:
  abs sqrt round(x[,digits]) floor ceil
  len lower upper num str trim ltrim rtrim (optional char set)
  sub(e, /re/, \"repl\" [, \"g\"])    KiB MiB GiB TiB
  unixt(e)  strftime(fmt, seconds)  (local time; zones Z, UTC,
  GMT, +hh:mm; epoch seconds or ms; RFC 2822; log format)
Replacement: \\0..\\9 \\{12} \\{name} \\\\ \\n \\t; any delimiter: s|a|b|

order by N counts output columns from 1; keys may be
expressions; asc is the default.

Example:
  :select $plan, count(), sum($seats) as total
          where $signed_up ~ /^2024/ order by 3 desc limit 5

See also:
  → :help csv         CSV view keys
  → :help             Back to overview
"
}
