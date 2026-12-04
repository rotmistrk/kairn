# CSV/TSV `:select` Query Language

## Status

Implemented: engine in `src/query/`, `:select` / `:noselect` on the CSV view
(`views/csv_view/query_mode.rs`), `:help select`.

Decisions made while building it:
- The M-x argument reaches the parser unevaluated: exec-table commands
  are dispatched before any Tcl evaluation.
- Errors name both columns: `(query col 6, command col 13)` for
  `select $id, $nope` (query: the text after `select `).
- `last(n, e)`: `last.1` is the final row, `last.2` the one before.
- `p(N, e)` and `median` interpolate linearly between ranks.
- The "cells are not times" count covers every row the query evaluated,
  before `limit`.
- An empty cell is never `<` or `>` anything; `==` compares text, so
  `$x == ""` finds empty cells.
- A string where arithmetic needs a number gives an empty result.
- The result tab shows `query:` before its title; saving is refused.

## Summary

A read-only query view over the table (CSV/TSV) mode of the editor.
`:select ...` replaces the table display with the query result.
`:select *` or `:noselect` restores the plain table.
Sort and filter hotkeys keep working on the result.

Design: SQL clause order + awk expression syntax. No existing language
covers `$N` column refs, `/re/` literals, and implicit group-by together;
the closest are Miller (`mlr`) and csvq. A hand-written parser in pure Rust
is small and avoids C dependencies (SQLite/DuckDB conflict with the
pure-Rust rule).

## Example

```
:select $id, $name, $5, sum($6*2 + 20), avg($7/1000)
    where $3 == 5 && $7 < 45 && $7 + $6*2 > 12
          && ($name ~ /Hello/ || $name !~ /world/)
    order by 2, $id desc, $4-5
    limit 100
```

## Grammar (EBNF sketch)

```
query      = "select" items [ "where" expr ] [ "group" "by" exprs ]
             [ "order" "by" keys ] [ "limit" INT ] ;
items      = "*" | item { "," item } ;
item       = ( expr | range ) [ "as" IDENT ] ;
range      = COLREF ".." INT ;                 (* $4..7 → $4,$5,$6,$7 *)
keys       = key { "," key } ;
key        = ( INT | expr | range ) [ "asc" | "desc" ] ;   (* INT = output column *)
exprs      = expr { "," expr } ;
expr       = or ;
or         = and { "||" and } ;
and        = not { "&&" not } ;
not        = [ "!" ] cmp ;
cmp        = sum [ ( "==" | "!=" | "<" | "<=" | ">" | ">=" ) sum
                 | ( "~" | "!~" ) REGEX ] ;
sum        = prod { ( "+" | "-" ) prod } ;
prod       = pow { ( "*" | "/" | "%" ) pow } ;
pow        = unary [ "^" pow ] ;               (* right-assoc *)
unary      = [ "-" ] atom ;
atom       = NUMBER | STRING | COLREF | call | "(" expr ")" ;
call       = IDENT "(" [ arg { "," arg } ] ")" ;
arg        = expr | REGEX ;
COLREF     = "$" INT | "$" IDENT | "${" any-text "}" ;   (* 1-based index, header, quoted header *)
REGEX      = "/" pattern "/" [ flags ] ;       (* flags: i, s, m *)
STRING     = '"' ... '"' ;
```

`$4-5` parses as `$4` minus `5`. Ranges use `..` (`:` is reserved for a
possible future `cond ? a : b`). Ranges are valid only in the select list
and `order by`.

## Types

- A cell that parses as a number is numeric; otherwise string.
- Comparisons are numeric when both sides are numeric, else string.
- Empty cells are skipped by aggregates; in arithmetic they are empty
  and propagate empty.

## Functions

### Aggregates

`count`, `min`, `max`, `sum`, `avg`, `median`, `p(N, expr)` (percentile),
`any(expr)`, `first(expr)`, `last(expr)`.

`any`, `first`, `last` take an optional count: `first(n, expr)` produces
`n` output columns named `first.1 .. first.N` (`any.1..`, `last.1..`).
With an alias, `first(n, expr) as col` produces `col.1 .. col.N`.
If two output columns would get the same name (e.g. two unaliased
`first(2, ...)`), the query fails with a parse error asking for `as`.
Missing values (group has fewer than `n` rows) are empty.
`first`/`last` use within-group order from the `order by` keys that are
row-level expressions (aggregate keys cannot order input rows).
`any` uses input order (cheapest).

### Implicit group by

If any aggregate appears in the select list, all non-aggregate select
items form the group key. An explicit `group by` overrides this.

### Scalar

- Math: `abs`, `sqrt`, `round(x [, digits])`, `floor`, `ceil`
- String: `len`, `lower`, `upper`, `num`, `str`,
  `trim(s [, chars])`, `ltrim(s [, chars])`, `rtrim(s [, chars])`
  (default: whitespace; `chars` is a set, e.g. `ltrim($id, "0")`),
  `sub(expr, /re/, "repl" [, "g"])`
- Units: `KiB(n)` = n / 2^10, `MiB(n)` = n / 2^20, `GiB(n)` = n / 2^30,
  `TiB(n)` = n / 2^40
- Time:
  - `unixt(str)` — best-effort parse to unix seconds (see below).
  - `strftime(fmt, int)` — chrono format string, unix seconds input.

### `unixt` parsing rules

Primary shape: `DATE [SEP TIME] [TZ]`, leading/trailing whitespace ignored.

- **DATE**: `yyyy-mm-dd`, `yyyy/mm/dd`, `yyyy.mm.dd`, or compact `yyyymmdd`.
  Month and day may be 1 or 2 digits in the delimited forms.
- **SEP** (date–time): space, `T`, or `_`.
- **TIME** (optional; missing fields are 0):
  `HH`, `HH:MM`, `HH:MM:SS`, compact `HHMM` / `HHMMSS`,
  optional fraction `.fff` or `,fff` after seconds.
  No time at all = midnight.
- **TZ** (optional, may be preceded by a space):
  - none → **local time**
  - `Z`, `UTC`, `GMT` → UTC
  - offsets `+04:00`, `+4:00`, `+0400`, `+04`, `-03:30`
  - other abbreviations (`PST`, `CET`, …) → not supported: result is empty
- **Local time DST edge cases**: an ambiguous time (fall back) uses the
  earlier instant; a nonexistent time (spring forward) is shifted forward
  by the gap.

Fallbacks, tried after the primary shape:
- plain number → epoch seconds; if > 1e11, epoch milliseconds.
  Exception: exactly 8 digits forming a valid `yyyymmdd`, or 14 digits
  forming `yyyymmddHHMMSS`, are parsed as dates, not epochs.
- RFC 2822: `Thu, 06 Jun 2024 10:30:00 +0000`
- common log format: `10/Oct/2000:13:55:36 -0700`

On failure the result is empty, and the number of unparseable cells is
reported in the status bar (no silent errors).

### Substitution `s/re/repl/flags`

Applied to a value with `~`, the same operator used for matching. The literal
kind decides the result: `/re/` gives a boolean match, `s/re/repl/` gives
the substituted string.

```
$name ~ s/(\w+)\s+(\w+)/\2, \1/
$path ~ s|^/home/[^/]+|~|          # alternate delimiter
upper($id ~ s/-//g)
```

`sub(expr, /re/, "repl" [, "g"])` is the equivalent function form and uses
the same replacement syntax.

**Precedence:** `~` sits at comparison level, so wrap a substitution in
parentheses when comparing its result: `($name ~ s/x//g) == "abc"`.

**Delimiters:** `/` by default. Any other non-alphanumeric, non-whitespace
character except `\` may be used (`s|..|..|`, `s#..#..#`), which helps with
paths.

**Pattern part (`re`):**
- `\<delim>` gives a literal delimiter. kairn removes the backslash before
  passing the pattern to the `regex` crate.
- Everything else passes through to the `regex` crate unchanged (`\d`,
  `\.`, `\b`, `(?P<name>...)`, etc.).

**Replacement part (`repl`):**

| Sequence | Meaning |
|---|---|
| `\0` | whole match |
| `\1` .. `\9` | capture group 1–9 |
| `\{12}` | capture group 12 (for numbers above 9) |
| `\{name}` | named group `(?P<name>...)` |
| `\\` | literal backslash |
| `\<delim>` | literal delimiter |
| `\n`, `\t` | newline, tab |
| `$`, `&` | literal characters (no special meaning) |
| `\` + anything else | parse error |

A reference to a group that doesn't exist is a parse error. A group that
exists but didn't participate in the match expands to empty.

Implementation: expand replacements with our own expander over
`regex::Captures`, not `Captures::expand`. That avoids having to translate
`\1` into `$1` and escape literal `$` as `$$`.

**Flags:**

| Flag | Meaning |
|---|---|
| `g` | replace all matches (default: first only) |
| `i` | case-insensitive |
| `m` | multi-line (`^`/`$` at line boundaries) |
| `s` | `.` matches newline |

An unknown flag is a parse error. The same `i`, `m`, `s` flags apply to
match literals `/re/flags`.

### String literals

`"..."` with escapes `\"`, `\\`, `\n`, `\t`. Any other `\x` is a parse
error.

## UX

- Result is read-only. Tab title indicator: `query:<filename>`.
- `:select *` or `:noselect` restores the full table.
- Sort/filter hotkeys still apply to the result rows.
- Parse errors show in the status bar + message ring with the column
  position of the error.

## Requirements / risks

- The M-x argument for `:select` must reach the parser **unevaluated**:
  if M-x arguments go through Tcl substitution, `$5` and `$name` would be
  replaced before parsing. Verify and bypass substitution for this command.
- Pure Rust only: `regex` for regexes, `chrono` for time.

## Open questions

- Case conversion in replacements (`\U`, `\L`, `\E` as in vim/perl) is not
  supported for now.
- Header detection interacts with CSV `#` comment/header detection
  (separate feature request) — `$name` needs the detected header row.

## Missing tasks (2025-11-29)

Done: the behavioral tests below are in `tests/csv_select_more.rs`
(group by, ranges, first/last/any, substitution, headerless table, dates,
limit 0 and empty results, quoting, a 12,000-row result, the message
ring). Query history is the command line's own history (Up/Down), tested in
`tests/csv_select_export.rs`. Exporting: `:w FILE` writes the shown table or
result to FILE (`:w! FILE` replaces an existing file; `.tsv` tabs, `.csv`
commas). Plain `:w` on a result stays refused. `:w NAME` on a text editor
tab still ignores NAME (known, not changed).

Gaps found when auditing the test matrix against the implementation.

Behavioral tests to add (`tests/csv_select*.rs`, on a real export of
hundreds of rows, driven by keys):
- `group by` with an explicit key, and an implicit group over two keys.
- Ranges (`$2..4`) in the select list and in `order by`.
- `first(n, e)` / `last(n, e)` / `any(n, e)` columns and the duplicate-name
  error shown in the status bar.
- `s/re/repl/flags` and `sub()` in a query run from the command line,
  including a `|` delimiter and a `$` in the replacement.
- A table without a header (`$1`, `$2`; `$name` gives a message).
- `unixt` / `strftime` on a column of dates.
- `limit 0`, an empty result (headers only), a query on a one-row table.
- Quotes and delimiters inside cells survive into the result.
- A result with 10,000+ rows scrolls and sorts without a visible stall.
- Message ring (F6) holds the error text, not only the status bar.

Features still open:
- Query history: Up/Down in the command line recalls earlier `:select`s.
- `:select` result export: `:w FILE` on a result writes the result
  (today saving a result is refused).
- Session persistence: reopening kairn does not restore a query (decide:
  restore the table only, which is today's behavior).
- Settings in place of constants: none known; check `limit` default.

See `tasks/017-dirty-tabs-close-and-csv-autosave.md` for the CSV
autosave setting and close confirmation, which affect table mode.
