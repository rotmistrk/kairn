# Diagrams in Markdown (R5)

Text diagrams in fenced blocks of `.md` files and todo notes are drawn as
character-grid pictures. The file keeps the text; drawing never changes it.
Same idea as the Markdown table frames.

Out of scope here: an interactive diagram editor (a separate feature).

## Behaviour

- A fenced block of a supported kind is **locked**: it shows the picture, not
  the text, and the cursor moves over it as over one object (`j`/`k` step
  past it).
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
| 2 | Dependencies | `mermaid` (`flowchart`, acyclic) and `deps` | Layered DAG: nodes in levels, edges down/right. `deps` is make-like: `target: prereq prereq`. |
| 3 | Flow | `mermaid` (`flowchart LR/TD`) | Cycles, decisions, subgraphs; needs cycle removal and edge routing around nodes. |
| 4 | Relations | `mermaid` (`erDiagram`, `classDiagram`) | Entities with fields, relationship ends and cardinality. |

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

## Open questions

- Dependencies: Mermaid `flowchart` only, or also the make-like `deps` fence?
- Cursor over a locked block: one step (the block is one object) or line by
  line (the picture is taller than the text and the mapping is not 1:1)?
