# Markdown Autoformat: Paragraphs and Tables

## Summary

Reformat Markdown in the editor:
- **Paragraphs**: reflow to a target width (like vim `gq` / emacs `fill-paragraph`).
- **Tables**: align pipe tables so columns line up.

## Status

- Step 1 (table model, `:fmt` for tables) is implemented: `:fmt`,
  `:fmt all`, and `:fmt` on a visual selection, in `.md` / `.markdown`
  files. Paragraph reflow, rendered tables and live editing are not
  built yet.
- Editor bugs found on the way, both fixed: format edits that did not
  start at offset 0 left the old text in place, and counts were ignored
  in visual mode (`5j` moved one line, `120G` jumped to the end).

- Step 2 (rendered tables, display only) is implemented: frames, wrapped
  cells, columns fitted to the pane (`md.table-min-col`), long words cut
  with a mark, `<br>`, `\|`, wide characters, sideways scroll for tables
  that cannot fit, `:md-tables [raw|rendered]` and `md.tables`. Row-aware
  scrolling is a general txv-edit hook (`LineLayout`), see below.
  Decision: a table stays rendered while the cursor is in it (no raw row);
  editing in place is step 3. Not done: search-match highlighting inside
  rendered rows, mouse (the editor has no mouse support).

- Step 3 (live editing in rendered tables) is implemented: Tab and
  Shift-Tab, Enter, Alt-Enter (`<br>`), `|` splits a cell, Ctrl-V `|` and
  `\|` for a literal pipe, Backspace/Delete merge with a red mark and
  status hint, `o`/`O`/`A`/`I`/`D`/`C` on cells, `h`/`l`/`j`/`k`/`0`/`$`/
  Home/End, `:md-sort [N] [asc|desc]`. The table is realigned on Tab,
  Shift-Tab, Enter, Esc from insert mode and structural edits, not on
  every keystroke (the screen already adapts live). Not done: `w`/`b`/`e`
  do not stop at cell borders, and `j`/`k` do not remember their column.

## Commands

- `:fmt` on a `.md` file formats the paragraph or table under the cursor.
- `:fmt` with a visual selection formats every paragraph and table in it.
- `:fmt all` formats the whole file.
- Optional: format on save, `set md.format-on-save false` (default off).

## Paragraph reflow

- Target width: `set md.wrap 80` (default 80).
- A paragraph is a run of non-blank lines that is not a structural block.
- Never reflowed: headings, fenced and indented code blocks, tables,
  HTML blocks, link reference definitions, front matter (`---` … `---`),
  horizontal rules, and lines ending in two spaces or `\` (hard breaks).
- List items: reflow the item text, keep the marker (`-`, `*`, `1.`),
  indent continuation lines to align with the text after the marker.
- Block quotes: keep the `> ` prefix on every line, nested levels included.
- Never break inside inline code spans, links (`[text](url)`), or
  autolinks. A single word longer than the width stays on its own line.
- Words are measured in display width (CJK and emoji count as 2).

## Table alignment

- Detect a pipe table: a header row, a delimiter row (`|---|:--:|--:|`),
  and body rows.
- Pad each cell to the column's maximum display width.
- Respect alignment markers: `:--` left, `:-:` center, `--:` right.
  Rewrite the delimiter row to the column width, keeping the markers.
- Escaped pipes (`\|`) and pipes inside inline code are not separators.
- Rows with fewer cells are padded with empty cells. Rows with more
  cells keep them and widen the table; the status bar reports the row.
- Leading/trailing pipes are normalized to present.

## Undo

Each `:fmt` is a single undo step.

## Live table editing (requested 2025-11-28)

While typing inside a pipe table (insert mode), the table keeps itself
formatted; no `:fmt` needed:
- Columns expand or squeeze to fit the cells as you type, including the
  delimiter row (`|---|`), which follows the column width.
- Insert a row and delete a row (keys/commands to define; a new row gets
  one empty cell per column).
- Typing `|` inside a row adds a column: every other row (header and
  delimiter included) gets an empty cell at that position.
- Sort the table body by the cursor's column, stable (equal keys keep
  their order), ascending or descending. Header and delimiter stay on top.
  Numeric columns sort by value, others by text.
- Automatic alignment by content:
  - integer columns align right;
  - decimal columns align on the `.`;
  - `$` is allowed as a currency prefix on integers (`$1200`, `$35`)
    and still counts as an integer column.

Open questions to settle before implementing:
- Do explicit `:--` / `--:` / `:-:` markers override content alignment?
- Is `$` also allowed on decimals (`$12.50`), and negative/thousands
  separators (`-$1,200`)?
- Cursor position after a reformat: same cell, same offset within it.

Answers (2025-11-28):
- Explicit `:--` / `--:` / `:-:` markers are the GFM standard, so they win
  over content-based alignment.
- `$` is allowed as a currency prefix.
- After any reformat (`:fmt` or live), the cursor stays at the same
  logical position: same cell, same character in the cell text (so on
  the same word).

## Long cells (wrapping) — design question, not decided

Wanted: long cells wrap onto following lines, in any column, on `:fmt`
and live, with words flowing back up on deletion and down on insertion.

GFM pipe tables have no multi-line cells: every line is a row, so a
wrapped line is a new row to GitHub and every other renderer. Options:
1. Wrap on screen only. The file keeps one line per row (valid GFM);
   the editor draws each long cell wrapped within its column. Editing a
   row never moves text between file lines.
2. Grid tables (`+---+` separators, Pandoc). Multi-line cells are
   standard there, and the separator lines mark where a row ends. Not
   rendered by GitHub.
3. Wrap in the file without separators. Ambiguous: a continuation line
   can't be told from a row with an empty first cell. Rejected.

For options 1 and 2 the edit model is the same. Treat one logical row
(all its lines) as the unit. Map the cursor to (row, cell, offset in
the cell text). Apply the edit to the cell text, then re-wrap the whole
row: each cell to its column width, row height = tallest cell. Map the
cursor back from (cell, offset). Words flow up on deletion and down on
insertion because lines are never edited directly.

Column widths when the table is wider than `md.wrap`: start from natural
widths, then narrow the widest text columns until the table fits.
Minimum: the longest word. Numeric columns never wrap.

Decision (2025-11-28): option 1, wrap on screen only.

## Rendered tables (proposed 2025-11-28)

The file stays a GFM pipe table, one line per row. The editor draws the
table with box-drawing frames (`│ ─ ┼`) and long cells wrapped inside
their column. Editing goes through the row model above.

- Typing `|` splits the cell at the cursor: the text after the cursor
  moves into a new column. Every other row gets an empty cell there, and
  the delimiter row gets `---`.
- Literal pipe: `Ctrl-V |` (vi's literal insert) or typing `\|`. Either
  way the file stores `\|` and the screen shows `|`. GFM needs the
  escape even inside code spans.
- Backspace at the start of a cell marks the column line on its left in
  red, and the status bar says "Backspace again merges the columns". A
  second Backspace merges this column into the left one in every row,
  joining the texts with a space; header names join too. Any other key
  clears the mark. Delete at the end of a cell does the same with the
  line on the right. A merge is one undo step.
- Row operations come for free, because one row is one file line:
  `dd`, `yy`, `p`, `o`, `O` delete, copy, paste and add rows.
- Tab / Shift-Tab move to the next / previous cell. `j`/`k` move by
  screen line inside a wrapped cell, then to the next / previous row.
- A setting shows the raw source instead (`md.tables raw|rendered`).

Phases:
1. `:fmt` aligns tables in the file text (no rendering).
2. Rendered tables, display only; editing a row shows its raw line.
3. Live editing in the rendered table (`|` split, merge, wrapping).

## Undo (live editing)

An insert session is one undo step, as in normal insert mode; a row
added or a column split or merged inside the session is part of it. In
normal mode each structural change (merge, `o`, sort, Tab's realign) is
one undo step.

## Tests (behavioral, realistic input)

Use real-sized documents: hundreds of lines mixing headings, long and
short paragraphs, nested lists, block quotes, fenced code, and tables
with uneven, multi-byte, and escaped-pipe cells. For each case assert:
- code blocks, headings, and front matter are byte-identical after format
- no line in reflowed paragraphs exceeds the width (except single long words)
- the word sequence is unchanged (formatting never adds or drops words)
- formatting twice gives the same result as formatting once
- tables: every row has the same display width, alignment markers kept

### Display width (proposed)

- Rendered tables fit the editor pane width (minus the gutter). This is
  display only, so it is unrelated to `md.wrap`, the file width for
  paragraphs.
- Columns start at their natural width. If the table is too wide, the
  widest text columns shrink first, down to `md.table-min-col`
  (default 14). Numeric columns never shrink or wrap.
- A word longer than its column breaks across lines at the column edge,
  with a dim continuation mark, instead of widening the column.
- If every column is at its minimum and the table still doesn't fit,
  only that table scrolls left/right, following the cursor; the rest of
  the document stays word-wrapped.

### Navigation (proposed)

- Tab / Shift-Tab: next / previous cell, row by row, in both modes. In
  insert mode, Tab in the last cell adds a row (as Org mode does).
- `h`/`l` move inside the cell text and step over the border into the
  next cell. `w`/`b`/`e` cross cells like any word motion.
- `j`/`k` move one screen line inside a wrapped cell, then to the same
  cell of the next / previous row.
- Enter (insert mode) goes to the same column of the next row, adding a
  row at the end. A row can't hold a newline. Alt-Enter inserts `<br>`,
  drawn as a line break inside the cell.
- `0`/`$` go to the start / end of the row; Home/End go to the start /
  end of the cell.
- A mouse click selects the cell under the pointer.

## Test matrix

Every case runs on realistic documents (hundreds of lines: headings,
paragraphs, lists, code blocks, several tables). Unit tests cover the
model; behavioral tests drive a real editor tab with keys.

### Step 1: table model and `:fmt`

| Area | Case | Expected |
|---|---|---|
| Parse | outer pipes present / absent / only on one side | same cells |
| Parse | `\|` inside a cell | one cell, the escape kept in the file |
| Parse | `` `a\|b` `` in a code span | one cell (GFM needs the escape there too) |
| Parse | `` `a|b` `` unescaped in a code span | two cells, as GFM renders it |
| Parse | empty cells, cells with only spaces | empty cells |
| Parse | delimiter row `---`, `:--`, `--:`, `:-:`, spaces around | aligns read |
| Parse | delimiter cell count differs from header | not a table |
| Parse | delimiter cell without `-` (`::`, `x`) | not a table |
| Parse | header + delimiter only (no body) | a table |
| Parse | single column `\| a \|` / `\|---\|` | a table |
| Detect | tables inside ``` / ~~~ fences, indented code | untouched |
| Detect | table right after a paragraph line, no blank line | the line before the delimiter is the header |
| Detect | table ends at a blank line, a heading, or a line without `\|` | following text untouched |
| Detect | two tables in one document | both found, separately |
| Detect | tables in block quotes / list items | untouched in step 1 |
| Width | ASCII, CJK (width 2), emoji | columns line up on screen |
| Align | explicit `:--` `--:` `:-:` | wins over content |
| Align | no marker, text column | left |
| Align | no marker, integers (`42`, `-7`, `$1200`) | right |
| Align | no marker, decimals (`3.5`, `12.25`, `$4.50`, `-0.125`) | aligned on `.` |
| Align | decimal column with some integers | integers line up as if ending at `.` |
| Align | numeric column with one text cell (`n/a`) | treated as text, left |
| Align | numeric column with empty cells | still numeric; empty cells blank |
| Shape | row with fewer cells | padded with empty cells |
| Shape | row with more cells | table widened: header and delimiter get cells, status bar names the row |
| Delim | delimiter row rewritten to column width | markers kept (`:---:`) |
| Stable | format twice | same as once |
| Stable | everything outside the table | byte-identical |
| Stable | CRLF file, file without final newline | kept |
| Cursor | cursor in a cell | same cell, same character after `:fmt` |
| Cursor | cursor on the delimiter row, in padding, on a pipe | nearest cell start |
| Undo | `:fmt` then `u` | whole table back in one step; `Ctrl-R` redoes |
| Command | `:fmt` in a table | that table only |
| Command | `:fmt all` | every table in the file |
| Command | `:fmt` outside any table | status message, buffer unchanged |
| Command | `:fmt` in a non-Markdown file | the built-in formatter (`:fmt!` behavior) |

### Step 2: rendered tables (display only)

| Area | Case | Expected |
|---|---|---|
| Frame | table in a Markdown buffer | box frame, header separator, file unchanged |
| Frame | `md.tables raw` | plain source lines |
| Fit | table narrower than the pane | natural widths, no wrap |
| Fit | wider: shrink order | widest text column first, down to `md.table-min-col` |
| Fit | numeric columns | never shrink or wrap |
| Wrap | long text cell in first / middle / last column | wraps inside its column; row height = tallest cell |
| Wrap | word longer than the column | broken at the edge with a continuation mark |
| Wrap | `<br>` in a cell | line break inside the cell |
| Scroll | all columns at minimum, still too wide | only the table scrolls, following the cursor |
| Resize | pane resized | re-fitted |
| Edit | cursor enters a row | that row shows raw (step 2) |
| Scroll | PgUp/PgDn, `G`, `gg` across tall rendered rows | lands on whole rows; cursor visible |

### Step 3: live editing

| Area | Case | Expected |
|---|---|---|
| Type | typing in a cell | column widths and wrap follow; cursor on the same character |
| Type | deleting words in a wrapped cell | words flow up; row height shrinks |
| Type | inserting words | words flow down; row height grows |
| Split | `\|` in the middle / start / end of a cell | new column there; every row and the delimiter get a cell |
| Literal | `Ctrl-V \|`, `\` then `\|` | file has `\|`, screen shows `\|`, no new column |
| Merge | Backspace at cell start | left column line red, status hint |
| Merge | Backspace again | columns merged in every row (texts joined with a space) |
| Merge | other key after the mark | mark cleared, key acts normally |
| Merge | Delete at cell end, twice | merge with the right column |
| Merge | first column / last column edge | no-op with a status message |
| Rows | `dd` `yy` `p` `o` `O` on a table row | delete/copy/paste/add rows |
| Nav | Tab / Shift-Tab, across row ends | next/previous cell; Tab in the last cell (insert mode) adds a row |
| Nav | `h` `l` at cell edges, `w` `b` `e` across cells | step into the neighbor cell |
| Nav | `j` `k` inside a wrapped cell, then to the next row | screen line, then same cell next row |
| Nav | Enter in insert mode | same column, next row; adds a row at the end |
| Nav | Alt-Enter | `<br>` inserted, shown as a break |
| Nav | `0` `$` / Home End | row start/end / cell start/end |
| Nav | mouse click | cursor in the clicked cell |
| Undo | each typed character | one undo step, reformat included |
| Undo | split, merge | one undo step each |
| Sort | sort by column, stable | equal keys keep order; numbers by value; header stays |
