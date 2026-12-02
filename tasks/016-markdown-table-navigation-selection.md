# Markdown tables: natural navigation and selection

Follows `014-markdown-autoformat.md`, step 3. Requested 2025-11-29.

## Status

Implemented and tested (`tests/md_table_edit_motion.rs`, `_rows.rs`,
`_select.rs`, `md_table_creation.rs`):
- arrows, h j k l, w b e, counts, sticky screen column for j/k;
- `v` inside a cell (clamped to it), `V` rows (touching the header takes
  the delimiter row too), Ctrl-V columns (h l 0 $ o extend, d y p P);
- `o`/`O` and Enter after the last row open a plain line; `|` first in it
  makes it a row, Backspace on it makes it a line again; Tab in the last
  cell still adds a real row;
- typing a table out: header, delimiter row (draws at once), rows.
Decisions: typing `|` at the end of a row that has no closing pipe is
text (so `| apples | 3 |` can be typed); Enter in the last row no longer
adds an aligned empty row (it opens a line, like `o`).
Painting (`tests/md_table_select_paint.rs`): `v` paints only the selected
characters of the cell, on every screen row the cell wraps over; `V` paints
the whole rows, Ctrl-V the whole columns. The character under the cursor
shows in the cursor's style.

## Navigation (insert and normal mode)

Arrows, `h j k l`, `w b e`, `0 $`, Home/End must behave naturally in a
rendered table:
- Left/Right and `h`/`l` step over characters, then across the cell
  border into the neighbouring cell. Up/Down and `j`/`k` go one screen
  row at a time (wrapped cells), keeping the screen column.
- `w` / `b` / `e` move by words and stop at cell borders (a cell's first
  and last word), never on a pipe or padding.
- The sticky column survives a run of `j`/`k`, also across the delimiter
  row and cells that are shorter.
- Counts work with every motion.
- Line numbers in the gutter stay file lines (one per row). The status
  bar shows the physical line and column in the file, not table cells.

## Selection

- `v` (stream): selects inside the current cell only. It cannot cross a
  cell border.
- `Ctrl-V` (block): selects whole columns, from the cursor column to
  where the motion ends, header and delimiter included.
- `V` (line): selects whole rows. Selecting the header or the delimiter
  row selects the whole table head; `V` over everything selects the whole
  table.
- `d`, `y`, `p`, `P`, `c` act on the selection:
  - columns: `d` deletes the columns (delimiter cells too), `y` yanks
    them, `p`/`P` paste them as columns after/before the cursor column;
  - rows: `d`/`y` take whole lines, `p`/`P` paste rows below/above;
  - a whole-table selection can be deleted, copied and pasted elsewhere.
- Undo: each of these is one undo step.
- Deleting all columns removes the table; deleting the last row leaves
  header and delimiter.

## Opening and closing rows

- `o` / `O` on a row add a new row. `o` on the last row adds a plain new
  *line* under the table (not a row). Typing `|` in position 1 of that
  line turns it into a row; deleting that `|` turns it back into a line.
  Tab in the last cell and Enter in the last row still add a row.

## Tests (behavioral, real documents)

Every item above, in a 300+ line document with several tables (narrow,
wrapped, CJK, escaped pipes, empty cells), in insert and normal mode,
at narrow and wide pane widths, with counts, and with undo/redo.
