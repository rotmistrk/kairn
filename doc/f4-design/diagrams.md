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
- **Yank, search and selection act on the text:** `yy` on a block yanks its
  source; a visual selection takes the whole block; a search match inside a
  block flips that block to text for as long as the cursor is in it.
- **Flip** between picture and text: `:md-diagrams raw|rendered|flip` and a
  key (default `gd` in normal mode on a block; rebindable, key class
  `md-diagram`). In text mode the block is ordinary editable text with
  language support (below); leaving it (Esc to normal mode and moving off, or
  flip) draws it again.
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

`md.diagrams rendered|raw`; `:md-diagrams [raw|rendered|flip]`; key class
`md-diagram` with action `flip`; `:help markdown` documents all of it.

## Testing

- Parser: tables of (text, model, diagnostics), including broken text.
- Layout and render: golden pictures (the expected canvas as text) per case;
  property checks: no overlapping nodes, every edge connected to both ends,
  deterministic output.
- Editor: headless tests as for tables (rendered frames on screen, file text
  unchanged, flip, cursor movement over a block, notes behave the same).

## Decisions

- Dependencies take both the make-like `deps` fence and Mermaid `flowchart`.
- A rendered block is one object for the cursor, with the scroll rules above.

## Risks to check in the core step

- The editor draws one source line as several screen rows (table wrapping)
  but not yet many source lines as one picture. The block's first line gets
  all picture rows and the others zero rows; if zero-height lines do not
  work with scrolling, use the fold mechanism for the hidden lines.
