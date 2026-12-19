# Diagrams in Markdown (R5)

Text diagrams in fenced blocks of `.md` files and todo notes are drawn as
character-grid pictures. The file keeps the text; drawing never changes it.
Same idea as the Markdown table frames.

Out of scope here: an interactive diagram editor (a separate feature).

## Behaviour

- A fenced block of a supported kind is **locked**: it shows the picture, not
  the text. The cursor is hidden on it; the gutter next to the picture is
  marked with a left half block (`▌`, a palette style; `|` in ascii glyphs).
  `j`/`k` move onto and past the block as over one object.
- **Tall pictures:** a picture is shown whole while it fits in 80% of the
  pane height. A taller one scrolls inside its place: Up/Down (`j`/`k`) move
  its view by 20% of the pane height, PgUp/PgDn by 60%; at its top or bottom
  edge the same key moves on to the line before or after the block. Wider
  pictures scroll sideways the same way (`h`/`l` 20% of the width).
- **Editing keys open the text:** a key that would change or select text on
  a picture (`x`, `dd`, `i`, `v`, `y`, ...) opens the block as text and is
  not used, so nothing happens to text you cannot see. A search match or a
  jump (`:12`, `G`) into a block opens it too, for as long as the cursor is in it.
- **Problems:** arriving on a block with errors or warnings puts "Diagram at
  line N: 1 error, 2 warnings; line 3: ..." in the status bar and message ring.
- **Flip** between picture and text: `:md-diagrams flip` and `M-d` (Option+d
  on macOS; class `global`, rebindable), and Enter on a picture. In text mode
  the block is ordinary editable text with language support (below); moving
  off it (or flipping again) draws it again.
- `:md-diagrams` with no argument flips every diagram of the tab;
  `md.diagrams rendered|raw` sets the default.
- A block with errors stays a picture when it can (tolerant parse: what
  parses is drawn, the rest is marked) and the message ring names the first
  error. A block that cannot be drawn at all shows its text with the error.
- Wider than the pane: scrolls sideways with the cursor, like tables.

## Diagram kinds, in order

| # | Kind | Fence | Notes |
|---|------|-------|-------|
| 1 | Swim lanes | `mermaid` (`sequenceDiagram`) | Participants are lanes, messages are rows. Deterministic layout; lands the whole pipeline. |
| 2 | Dependencies | `deps` (make-like) and `mermaid` (`flowchart`, acyclic) | Layered DAG: nodes in levels, edges down/right. |
| 3 | Flow | `mermaid` (`flowchart LR/TD`) | Cycles, decisions, subgraphs; needs cycle removal and edge routing around nodes. |
| 4 | Relations | `mermaid` (`erDiagram`, `classDiagram`) | Entities with fields, relationship ends and cardinality. |

### The `deps` fence (make-like)

```deps
app: main.o util.o
	link
main.o: main.c config.h ; cc
util.o: util.c config.h
	cc -O2
```

- `target: prereq prereq` is a rule; a name on the left or right is a node.
- The command is an option and becomes a **label on the connectors** of that
  rule: the first indented line, or the text after `;`. Labels are meant to
  be short: shown up to 12 cells, longer ones cut with `…` (the full text is
  in the source). Without a command the connectors have no label.
- Arrows point from a prerequisite to its target (build order, prerequisites
  first), levels run top to bottom; `deps lr` after the fence name lays them
  left to right. A cycle is an error with the rule names, and what is not on
  the cycle is still drawn.
- Several rules for one target add prerequisites; a target without a rule is
  a plain node.

Only a documented subset of Mermaid is supported; the help lists it. What is
not supported is reported as a warning, not dropped silently.

## Pipeline

```
text --parse (tolerant)--> model + diagnostics --layout--> placed model
     --render--> cell canvas --overlay--> the block's lines
```

- **parse**: one tolerant parser per kind. It never fails: it returns the
  model of what it understood and a list of diagnostics (error, warning)
  with line and column. It also returns token spans for highlighting and the
  position context for completion.
- **layout**: pure function, model to coordinates on an integer grid. No
  terminal knowledge.
- **render**: coordinates to a canvas of (char, role) cells; roles map to
  palette styles (no colours in the renderer).
- **overlay**: the editor draws the canvas in place of the block, the same
  way it draws table frames (`line_layout`).

Modules (each one concern): `diagram/model`, `diagram/lex`, `diagram/<kind>_parse`,
`diagram/<kind>_layout`, `diagram/canvas`, `diagram/route` (connector routing on
the grid), `diagram/<kind>_render`, `views/editor/diagram_*` (overlay, flip,
keys), `diagram/lang` (the language support below).

## Language support (LSP-like, in-process)

Not a language server process: the parsers already know the language.

- **Highlighting**: token spans by role (keyword, participant, arrow, label,
  string) become editor syntax styles inside the fence, in text mode.
- **Diagnostics**: errors and warnings shown in the gutter, the status bar
  and the Problems list, like LSP diagnostics. Partial text is normal: only
  what cannot be recovered is an error.
- **Completion**: keywords, arrow forms, and the names already used in the
  block (participants, nodes, entities), from the parse context at the
  cursor.
- **Hover / outline** (later): participant or node definition.

## Settings, commands, keys

`md.diagrams rendered|raw`; `:md-diagrams [raw|rendered|flip]`; `M-d`
(`global` action `diagram-flip`); `:help markdown` documents all of it.

## Testing

- Parser: tables of (text, model, diagnostics), including broken text.
- Layout and render: golden pictures (the expected canvas as text) per case;
  property checks: no overlapping nodes, every edge connected to both ends,
  deterministic output.
- Editor: headless tests as for tables (rendered frames on screen, file text
  unchanged, flip, cursor movement over a block, notes behave the same).

## Graph layout (dependencies, later flowcharts)

1. Layers: longest path from the sources; arrows that close a cycle (found
   by a depth-first search) are cut first.
2. Long arrows pass through a one-cell pass slot in every row they skip, so
   every piece joins neighbouring rows.
3. Order within rows: four down-and-up sweeps sorting by the mean position
   of the neighbours in the row before.
4. Placement: slots packed left to right with three cells between, each
   row centred under the widest. A node with a labelled arrow is wide
   enough for the label right of its arrow head.
5. Arrows between two rows: the arrows into one slot share a horizontal
   line on a track (a screen row); lines that overlap get different tracks,
   lines that meet only at a shared source share one (`┌──┴──┐`). A grid of
   line directions picks the junction characters.

6. Arrows that close a cycle are drawn going up: the pieces run from the
   higher box down to the lower one, the head (`▲`) is under the box they go
   to, and both ends join their boxes off centre (boxes with such an arrow
   are four cells wider), so they do not meet the boxes' own arrows.
7. Flowcharts use the same layout; node shapes change only the corners.
8. Left to right (`deps lr`, `flowchart LR`): the same rows, ordering and
   tracks with the axes swapped. Rows become columns (boxes left aligned,
   stacked one row apart), tracks are columns, an arrow leaves a box's right
   border (`├`) and enters the next box's left border (`▶`); its label sits
   above its last stretch. Boxes an arrow going back joins are two rows
   taller, so it joins off the middle row (`◀`, `┤`).

9. ER and class diagrams use the same layout. Arrows have a mark and a
   text at each end (`△ ◆ ◇ ▼`, cardinalities); boxes can have
   compartments of lines (attributes, methods), so rows are as tall as
   their tallest box. Arrows leaving a box with different marks get points
   of their own along the border (ports); arrows with the same mark share
   one. Left to right, boxes with compartments are joined at their label
   row and ports avoid separator rows; texts at an arrow's start sit on the
   arrow after its mark.

10. Language help is built from what the parsers return (token spans,
    diagnostics), per tab, when the text or a block's state changes:
    colours (editor highlight ranges, background kept) and squiggly
    underlines for blocks shown as text, gutter signs (on the fence line
    of a picture), and the Problems list under a key of its own per file
    (`path` + tab + `diagram`), so a Markdown language server's problems
    stay. Ctrl-N in a block shown as text completes locally.

11. Subgraphs: every slot is in band 0 or in its subgraph's band; rows
    are sorted by band and every band keeps the same place across all
    rows (as wide as its widest row, two cells of room each side), so a
    frame holds only its members. Top to bottom, a row where a subgraph
    starts gets one more row above its heads for the frame line; left to
    right, a frame's right line gets two columns of its own. Frames are
    drawn last on blank cells (arrows stay whole), the title where no arrow
    crosses the top line, else on the bottom line.

Not yet: nested subgraphs as nested frames (drawn side by side), `RL`/`BT` as their own directions (drawn as `LR`/`TD`),
placement that pulls nodes under their parents.

## Decisions

- Dependencies take both the make-like `deps` fence and Mermaid `flowchart`.
- A rendered block is one object for the cursor, with the scroll rules above.

## Risks to check in the core step

- Done: txv's `LineLayout` has `hidden()` (a line of no rows),
  `with_hidden_cursor(row)` and `with_gutter_mark`; the delegate hook
  `settle_cursor` keeps the cursor off hidden lines. The opening fence line
  carries the picture.
