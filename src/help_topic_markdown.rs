//! Help topic: Markdown files and todo notes (tables, `:fmt`, `:md-sort`).

use txv_core::key_help::KeyHelpEntry;

use crate::help_topic_keys::{class_section, SEE_ALSO};

const INTRO: &str = "\
Markdown (.md) files, and todo notes (N in the todo panel), draw pipe tables
with frames. The file keeps one line per row: drawing never changes it.

  Typing a table   A line that starts with | and, under it, a delimiter line
                   (|---|---|) make a table; every following line that starts
                   with | is a row.
  Columns          Number columns (42, -7, $1,200, 3.5) are right-aligned,
                   text is left-aligned; colons in the delimiter row
                   (:--  :-:  --:) decide when present. Long cells wrap inside
                   their column, text columns shrink to md.table-min-col
                   when the table is wider than the pane, and a table that
                   still does not fit scrolls sideways with the cursor.
  Line breaks      Alt-Enter in insert mode writes <br> inside the cell.
  A literal |      Ctrl-V, then |, in insert mode: text, not a new column.

Diagrams: a ```mermaid block that starts with sequenceDiagram (swim lanes)
is drawn as a picture; the file keeps the text. On a picture there is no
cursor and the gutter is marked; j/k step over it (a picture taller than
80% of the pane scrolls 20% per j/k, 60% per PgUp/PgDn first), h/l scroll
a wide one. Enter, M-d or :md-diagrams flip open it as text; moving off
draws it again. Editing keys open it instead of editing. A block with
problems says so in the status bar when you arrive on it.
A block shown as text (opened, or :md-diagrams raw) has its keywords,
names, arrows and labels coloured and its problems underlined; problems
also get a ● in the gutter (on the fence line of a picture) and are listed
in Problems. Ctrl-N in insert mode offers the block's names, keywords and
arrows.
Swim lanes: participant, actor, A->>B / -->> / -> / --> / -x / --x / -) / --)
messages, Note left of / right of / over A[,B]. loop, alt, opt, par, rect,
activate and the like are read but not drawn (a warning).
Dependencies: a ```deps block holds make-like rules, `target: prereqs`.
Arrows go from each prerequisite to its target, top to bottom. The rule's
command (the first indented line, or the text after ;) labels its arrows,
cut at 12 cells. # starts a comment. A cycle is an error; its closing
arrow is drawn going up. `deps lr` draws left to right.
Flowcharts: a ```mermaid block that starts with flowchart or graph. Nodes
A, A[box], A(round), A([round]), A((round)), A[[box]], A{decision},
A{{decision}}; arrows --> --- -.-> -.- ==> === --x --o (longer dashes are
the same), labels -->|text| or -- text -->; chains A --> B --> C and
groups A & B --> C; ; separates statements, %% starts a comment. An arrow
back up (a loop) comes into its box from below, off centre, with a ▲.
subgraph id [Title] ... end frames the nodes named inside it (a node stays
in the first subgraph that names it; nested ones are drawn side by side).
flowchart LR draws left to right (labels above the arrows, a loop back
comes in with ◀); RL is drawn left to right and BT top to bottom.
classDef, style, click and the like are read but not drawn.
ER diagrams (```mermaid erDiagram): entities, attribute blocks A { type
name PK }, relationships A ||--o{ B : label (.. is dotted); each end's
cardinality is written as 1, 0..1, 1..* or 0..*.
Class diagrams (```mermaid classDiagram): class A { members }, A : member
(methods, with parentheses, go in their own compartment), generics A~T~,
relations <|-- *-- o-- --> -- ..> ..|> .. (and mirrored), \"1\" \"*\"
cardinalities, : label, direction LR. Arrows with the same mark share one
(an inheritance tree under one △); annotations and notes are not drawn.

";

const COMMANDS: &str = "\
─── Commands ────────────────
  :md-tables [raw|rendered]   Show this tab's tables as plain text or drawn
                              (no argument: switch); the default for all
                              tabs is the setting md.tables
  :fmt                        Align the table at the cursor (the file text)
  :fmt all                    Align every table in the file
  :fmt 12-40                  Align the tables touching lines 12 to 40
  :'<,'>fmt                   Align the tables in the visual selection
  :md-diagrams [raw|rendered|flip]
                              Diagrams as pictures or text, or open/close the
                              one under the cursor (M-d). Setting md.diagrams
  :md-sort [N] [asc|desc]     Sort the table's rows by column N (from 1; the
                              cursor's column without N); equal rows keep
                              their order
  Todo notes take the same commands and keys. :w saves the note into the
  todo item; there is no file behind it.

Settings (init.tcl): md.tables rendered|raw, md.table-min-col N,
md.diagrams rendered|raw.
Rebind the table keys with the key classes md-table.normal and md-table.insert
(keymap list md-table.normal); keys they do not bind are the editor's.

";

const SEE_ALSO_MD: &str = "\
See also:
  → :help editor      Editor (vim) keys and ex commands
  → :help keymap      Rebinding keys
  → :help todo        Todo panel keys
";

/// The Markdown page: what drawing does, the table keys, the commands.
pub(crate) fn help_markdown(entries: &[KeyHelpEntry]) -> String {
    let mut s = String::from(INTRO);
    s.push_str(&class_section(
        entries,
        "md-table.normal",
        "In a table — Normal Mode (keymap list md-table.normal)",
    ));
    s.push_str(&class_section(
        entries,
        "md-table.insert",
        "In a table — Insert Mode (keymap list md-table.insert)",
    ));
    s.push_str(COMMANDS);
    s.push_str(SEE_ALSO_MD);
    s.push_str(&SEE_ALSO.replace("See also:\n", ""));
    s
}
