# Markdown Autoformat: Paragraphs and Tables

## Summary

Reformat Markdown in the editor:
- **Paragraphs**: reflow to a target width (like vim `gq` / emacs `fill-paragraph`).
- **Tables**: align pipe tables so columns line up.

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

## Tests (behavioral, realistic input)

Use real-sized documents: hundreds of lines mixing headings, long and
short paragraphs, nested lists, block quotes, fenced code, and tables
with uneven, multi-byte, and escaped-pipe cells. For each case assert:
- code blocks, headings, and front matter are byte-identical after format
- no line in reflowed paragraphs exceeds the width (except single long words)
- the word sequence is unchanged (formatting never adds or drops words)
- formatting twice gives the same result as formatting once
- tables: every row has the same display width, alignment markers kept
