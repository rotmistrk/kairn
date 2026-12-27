# kairn

```
╦╔═╔═╗╦╦═╗╔╗╔
╠╩╗╠═╣║╠╦╝║║║
╩ ╩╩ ╩╩╩╚═╝╚╝
```

A TUI IDE oriented around [Kiro](https://kiro.dev) AI. Named after *cairn* — stacked stones marking a trail.

## What It Does

Three-panel TUI with a vim editor, terminal emulator, and file/git/todo tree — all wired together through an MCP server so Kiro AI can see and control everything. Scriptable via Tcl.

## Quick Start

```bash
make setup              # enable pre-commit hook (once per clone)
make release
./target/release/kairn
```

Build output does not stay in the checkout: `target` is a link to
`$BUILD_ROOT/kairn/<checkout>`, `BUILD_ROOT` defaulting to
`${TMPDIR:-/tmp}/build` (set either in your environment to build elsewhere).
`make` and the pre-commit hook create it, also after a reboot empties
`/tmp`; before a bare `cargo build` there, run `hooks/build-dir.sh`.

Press `F1` for interactive help. Press `M-x` (Alt-x) for command mode.

## Documentation

- In kairn: `F1` (or `M-x help`) opens the help overview; every page is
  linked from it (Enter on a `→ :help` line). The key pages are made
  from the live bindings, so they show your keys.
- [doc/tcl-reference.md](doc/tcl-reference.md): every Tcl command, the
  config files, key bindings (`keymap`) and the status bar (`statusbar`).
- [doc/example-init.tcl](doc/example-init.tcl): every setting, with its
  default — copy it to `~/.config/kairn/init.tcl`.
- [CONVENTIONS.md](CONVENTIONS.md) and [doc/code-structure-sop.md](doc/code-structure-sop.md):
  for contributors.

## Layout

```
Wide (≥300 cols):        Tall (≤200 cols):
┌────┬──────┬─────┐     ┌────┬──────────────┐
│Tree│Editor│Term │     │Tree│   Editor     │
│Git │      │     │     │Git ├──────────────┤
│Todo│      │     │     │Todo│  Terminal    │
└────┴──────┴─────┘     └────┴──────────────┘
```

Panels: Left (tree/git/todo tabs) · Center (editor) · Right/Bottom (terminal).
A tab shows its index, kind and name, the program's own title (terminals),
then a state word and a badge: `₂Kiro│review│kiro: Read the todo…│working ◐`.
Auto-switches between Wide and Tall based on terminal width (configurable thresholds).

## Key Bindings

### Global

| Key | Action |
|-----|--------|
| `F1` | Help |
| `F2` / `F3` / `F4` | Focus: Tree / Editor / Terminal |
| `F5` | Zoom (maximize focused panel) |
| `F6` | Messages |
| `Ctrl-Q` | Quit |
| `Ctrl-Z` | Suspend to shell |
| `Ctrl-D` | Diff current file vs HEAD |
| `Ctrl-L` | Repaint screen |
| `M-x` (Alt-x / ≈) | Command mode |
| `Ctrl-Shift-←/→` | Focus prev/next panel |
| `Ctrl-Shift-↓` | Tab dropdown picker |
| `Ctrl-Shift-↑` | Terminal scroll mode on/off (arrows, PgUp/PgDn, Home/End scroll; Esc leaves) |
| `Alt-0` | Tab dropdown (list all tabs) |
| `Alt-1..9` | Select tab by number |
| `Alt-;` / `Alt-'` | Next / previous tab |
| `Alt-w` | Close active tab |
| `Alt-,` | Toggle tree panel |
| `Alt-.` | Toggle tools panel |
| `Alt-/` | Zoom toggle |
| `Alt-\` | Cycle layout mode |
| `Ctrl-W` | Split prefix (s:split, v:vsplit, c:close, o:only, w:cycle, m:move, +/-:resize, =:equalize) |
| `≠` / `–` (macOS Option-= / Option--) | Grow / shrink subpanel (elsewhere: `keys.subpanel_grow` / `keys.subpanel_shrink`, no default) |
| `Alt-Shift-←/→` | Resize panel horizontally |
| `Alt-Shift-↑/↓` | Resize panel vertically |
| `PgUp/PgDn` | In a terminal: go to the program (`terminal.pageup scroll` makes them scroll back) |

Every key can be rebound (`keymap bind`, see `:help keymap`); `:help keys`
lists the keys as they are now. The lists below are the defaults.

### Editor (Vim)

Normal mode: `h/j/k/l`, `w/b/e`, `0/$`, `gg/G`, `dd/yy/p`, `u/Ctrl-R`, `.`, `v/V`, `>>/<<`, `f/t`, `%`

LSP: `gd` (definition), `gr` (references), `gR` (rename), `K` (hover)

Visual: extend selection, `d/c/y/>/<`, `:` for ex commands

Search: `/pattern`, `n/N`, `*/#`

Ex: `:w`, `:q`, `:wq`, `:%s/pat/rep/g`, `:set wrap`, `:diff`, `:diff -y` (side-by-side), `:diff -w` (ignore ws), `:diff --base <ref>`, `:revert`, `:nodiff`, `:blame`, `:noblame`, `:e <path>`, `:split`, `:vsplit`, `:only`

Insert: `Esc` to exit, `Ctrl-N/P` for completion

### Diff Mode

| Key | Action |
|-----|--------|
| `j/k` | Move down/up |
| `Space` / `PgDn`, `PgUp` | Page down / up |
| `n/N` | Next/previous hunk |
| `g/G` | Jump to start/end |
| `R` | Revert hunk under cursor |
| `Enter` / `Esc` / `q` | Exit diff mode |
| `:` | Command line |

Side-by-side diff (`:diff -y`): left=base, right=current, aligned with gaps. Same navigation keys; `q`/`Esc` exits.

### File Tree

`j/k` navigate, `Enter` open / expand (focus stays), `→` open and focus the editor, `←` collapse, `Home/End` first/last, `/` filter (fuzzy match)

File operations via `Alt-f` (ƒ on macOS) prefix:

| Key | Action |
|-----|--------|
| `n` | New file (in cursor directory) |
| `N` | New directory |
| `d` | Delete file/directory |
| `r` | Rename/move |
| `c` | Copy |
| `m` | Mark/unmark toggle |
| `u` | Unmark all |
| `M` | Move marked to cursor directory |
| `C` | Copy marked to cursor directory |

### Git Panel

`s` stage, `u` unstage, `x` untrack, `c` commit

### Todo Panel

`Space` toggle done, `!` mark important, `e` edit, `n` new sibling, `b` new child, `d` delete, `J/K` swap, `H/L` promote/demote, `Enter` / `N` open note (N: and focus it), `i` in progress, `\` pause, `+/-` priority, `>/<` level of effort, `/` filter

### Results View (grep/references/errors)

`j/k` navigate, `Enter` open (keep focus), `→` open (focus editor), `n/p` next/prev + open, `Ctrl-C` stop the search, `q` / `Esc` close

### CSV/Table View

`h/j/k/l` navigate cells, `g/G` first/last row, `0/$` first/last column, `Enter` edit cell, `a/d` add/delete row, `v` visual, `y/p` yank/paste, `u/Ctrl-R` undo/redo, `s` sort, `f/F` filter/clear, `Ctrl-F` clear all filters, `:select` query (`:help select`)

### Markdown Tables

Pipe tables in `.md` files, and in todo notes (`N` in the todo panel), are drawn with frames. The file keeps one line per row: drawing never changes it. A header line starting with `|` and a delimiter line under it (`|---|---|`) make a table at once.

Number columns are right-aligned, text left-aligned (colons in the delimiter row win). Long cells wrap inside their column; text columns shrink to `md.table-min-col` when the table is wider than the pane, and a table that still does not fit scrolls sideways with the cursor.

Normal mode in a table: `Tab`/`Shift-Tab` next/previous cell (`Tab` in the last cell adds a row), `Enter` same column one row down, `h/j/k/l` inside the cell or row, `0/$` first/last cell, `w/b/e` words across cells, `Ctrl-V` select columns, `p/P` paste rows or columns, `o/O` new row below/above, `A/I` insert at cell end/start, `D/C` clear/change the cell. Insert mode: `|` splits the cell into a new column, `Backspace` at a cell start (or `Delete` at its end) merges columns, `Alt-Enter` writes `<br>`, `Ctrl-V |` a literal pipe, `Esc` leaves and aligns the table. Keys the table does not bind are the editor's; rebind the classes `md-table.normal` and `md-table.insert`.

Commands: `:md-tables [raw|rendered]` (one tab; `md.tables` sets the default), `:fmt` / `:fmt all` / `:fmt 12-40` / `:'<,'>fmt` align tables, `:md-sort [N] [asc|desc]` sorts by a column. `:help markdown` has the key list.

### Markdown Diagrams

A ```` ```mermaid ```` block that starts with `sequenceDiagram` (swim lanes) is drawn as a picture; the file keeps the text. On a picture there is no cursor and the gutter is marked; `j/k` step over it (a picture taller than 80% of the pane first scrolls 20% per `j/k`, 60% per PgUp/PgDn), `h/l` scroll a wide one. `Enter`, `M-d` or `:md-diagrams flip` open it as text, and moving off draws it again; editing keys open it instead of editing hidden text. A block with errors is still drawn from what parses, and arriving on it names the first error. `:md-diagrams raw|rendered` switches a tab, `md.diagrams` sets the default. Swim lanes support participants, actors, the eight Mermaid arrow forms and notes; `loop`/`alt`/`opt`/... are read but not drawn.

A ```` ```deps ```` block holds make-like rules (`target: prereq prereq`) and is drawn as a dependency graph, prerequisites above their targets. The rule's command (the first indented line, or the text after `;`) labels its arrows, cut at 12 cells; `#` starts a comment; a cycle is reported and its closing arrow drawn going up. ```` ```deps lr ```` draws left to right.

```deps
app: main.o util.o
	link
main.o: main.c config.h ; cc
```

A ```` ```mermaid ```` block that starts with `flowchart` or `graph` is drawn the same way: boxes, rounded boxes and decisions, solid, dotted (`-.->`) and thick (`==>`) arrows, arrows without heads (`---`), a label per arrow (`-->|yes|`, `-- yes -->`), chains and `&` groups. An arrow going back up (a loop) enters its box from below with `▲`. `flowchart LR` draws left to right (`RL` as `LR`, `BT` as `TD`). `subgraph id [Title] … end` frames the nodes named inside it, titled where no arrow crosses the frame; `classDef`, `style` and the like are read but not drawn. Mermaid `erDiagram` (entities, attribute blocks, relationships with their cardinalities written at both ends) and `classDiagram` (attribute and method compartments, `<|--` `*--` `o--` `-->` `..>` `..|>` relations with `△ ◆ ◇ ▼` marks, cardinalities, generics, `direction LR`) are drawn with the same layout; arrows with the same mark at a box share one point, so an inheritance tree hangs under one `△`. Wide characters (CJK, emoji) are measured by display width everywhere.

Diagram text has language help without a language server: a block shown as text (opened, or `:md-diagrams raw`) has its keywords, names, arrows and labels coloured and its problems underlined; problems get a `●` in the gutter (on the fence line of a picture) and are listed in Problems, next to (not replacing) a Markdown language server's; `Ctrl-N` in insert mode offers the block's names, keywords and arrows. Design: `doc/f4-design/diagrams.md`.

### Structured View (JSON tree)

`j/k` navigate, `Space/l/→` expand/collapse, `h/←` collapse/parent, `Tab` cycle column, `Enter` edit, `n` new sibling, `b` new child, `d` delete, `t/T` cycle type, `J/K` swap, `H/L` promote/demote, `u/Ctrl-R` undo/redo

## Commands (M-x)

| Command | Description |
|---------|-------------|
| `help` | Show help |
| `quit` | Quit |
| `edit <path>` / `e <path>` | Open file |
| `save` | Save current file |
| `close` | Close current tab |
| `shell` | New shell tab |
| `claude [--name=tab] [--new] [claude options]` | Claude Code tab `Claude│tab`, named, saved and restored like Kiro tabs (see Claude Code below) |
| `kiro [--agent=name] [--name=tab] [--new]` | Kiro AI tab `Kiro│tab` (default: the smallest free number). An open name is focused; a closed one is reopened with its conversation, `--new` starts it fresh. Tabs are saved as they change and restored with their own session (`kiro.restore`); closed ones are kept (`kiro.history`) and completed by `--name=`; `--resume-id=` completes every Kiro session of the project |
| `build` / `run` / `test` | Build integration |
| `test-file` / `test-at-cursor` | Targeted tests |
| `next-error` / `prev-error` | Error navigation |
| `grep <pattern>` | Project-wide search |
| `grep -a <pattern>` | Search all workspace roots |
| `add-root <path>` | Add workspace root directory |
| `remove-root <path>` | Remove workspace root |
| `diff` | Diff current file |
| `lsp-rename <name>` | Rename symbol |
| `lsp-status` | Show LSP status |
| `code-action` | LSP code actions |
| `paste` | System clipboard paste |
| `theme dark/light/auto/toggle` | Switch theme |
| `git-stage/unstage/untrack <f>` | Git operations |
| `git-commit <msg>` | Commit |
| `new-file <path>` | Create file (and parent dirs) |
| `new-dir <path>` | Create directory |
| `delete-file <path>` | Delete file or directory |
| `rename-file <old> <new>` | Rename/move file |
| `copy-file <src> <dest>` | Copy file or directory |
| `tab-rename <name>` | Rename tab |
| `tab-next` / `tab-prev` | Switch tabs |
| `split [<file>]` / `vsplit [<file>]` | Split editor |
| `struct` / `text` | Switch view mode |
| `tab` | Open current file as CSV/TSV table |
| `blame` / `noblame` | Show/hide git blame |
| `log` | Show git log |
| `messages` | Show messages window |
| `zoom` | Zoom toggle (maximize panel) |
| `layout` | Cycle layout mode (auto/wide/tall) |
| `move-tab` | Move tab to other subpanel |
| `cycle-subpanel` | Cycle focus between subpanels |
| `toggle-tree` / `toggle-tools` | Show/hide side panels |
| `grow` / `shrink` | Resize panel horizontally |
| `grow-v` / `shrink-v` | Resize panel vertically |
| `grow-subpanel` / `shrink-subpanel` | Resize subpanel |
| `focus-left/right/up/down` | Directional focus |
| `undo` / `redo` | Undo / redo in the focused editor, table or tree |
| `save!` (`w!`) `<file>` | Write to a file, replacing it |
| `set <option>` | Set an editor option |
| `replace /pat/repl/` (`sed`) | Find and replace across the workspace roots |
| `select <query>` / `noselect` | Query a CSV table (`:help select`) |
| `git-base [repo] <commit>` | Baseline the Git panel (no argument: clear) |
| `problems` | Diagnostics panel |
| `clipboard` | Clipboard ring |
| `scroll` / `peek` | Terminal scroll mode / show the terminal under kairn |
| `lsp start\|stop\|restart` | LSP control |
| `md-tables` / `md-sort` / `md-fmt` | Markdown tables: raw or drawn / sort / align |
| `perf [show \| on [MS] \| off \| reset]` | Where kairn spends its time: `on` records how long background tasks, ticks, commands and scans take (calls over MS, default 2, are logged at WARN); `show` lists the biggest users with the load and thread count in the message ring (F6) |
| `scan [show [PATH] \| set\|add\|del PATTERN -option value \| reset PATTERN \| groups]` | Scan limits: what kairn skips and how deep it looks in `~`, `/` and large directories (`:help scan`) |
| `fmt!` | Format with the built-in formatter |
| `welcome` | Welcome screen |
| *anything else* | Evaluated as Tcl script |

`:help commands` lists them all, generated from the command table.

## Configuration

Config is Tcl. Loaded in order, in one interpreter (later overrides earlier):

```
~/.config/kairn/init.tcl     Settings (and anything else)
~/.kairn/config.tcl          Your procs, hooks, key bindings
.kairn/init.tcl              The project's procs, hooks, key bindings
~/.kairn/plugins/*/init.tcl  Plugins, by name
.kairn/plugins/*/init.tcl    Project plugins (replace a home plugin of the same name)
```

Every file can hold settings (`set name value`), procs, hooks and key
bindings; a later one overrides an earlier one, so a project's
`.kairn/init.tcl` can change a setting for itself. Plugins reload when
their `init.tcl` changes.

Example (`~/.config/kairn/init.tcl`):
```tcl
set editor.wrap false
set editor.number true
set editor.tabstop 4
set terminal.scrollback 5000
set theme.mode "dark"
set window.title-expr {kairn:[system user]@[system hostname 1]:[system short-pwd 20][system busy]}
```

See `doc/example-init.tcl` for all settings including colors and LSP config.
See `doc/tcl-reference.md` for the full scripting API reference.

## Tcl Scripting

Any M-x command that isn't a built-in is evaluated as Tcl. Available namespaces:

| Namespace | Operations |
|-----------|-----------|
| `editor` | open, save, save-all, close, goto, insert, undo, redo, search, clear-highlight, mark, jump-mark, set, current-file, current-line, current-col, modified?, filetype, get-selection, replace-selection, get-line, delete-line, replace-word, diff-revert |
| `view` | focus, message, status, theme, zoom, toggle-tree, toggle-tools, layout |
| `build` | run, test, test-file, test-at-cursor, next-error, prev-error |
| `lsp` | hover, definition, references, rename, format, start, restart, stop, timeout, args, env |
| `lsp-server` / `lsp-disable` | `lsp-server <lang> <cmd ...>` sets a language's server; `lsp-disable <lang>` turns it off |
| `git` | stage, unstage, commit, blame, noblame, untrack, log, diff, base |
| `grep` | `grep ?-i? ?-w? ?-F? <pattern>`: search every workspace root |
| `todo` | add, remove, complete, toggle-important, edit, swap, promote, demote, list |
| `split` | vsplit, hsplit, close, focus, open, direction, linked |
| `keymap` | bind, unbind, prefix, list, actions, classes |
| `statusbar` | show, hide, list, clear, paging, verbosity |
| `hook` | add, remove, list (events: `:help hooks`) |
| `scan` | set, add, del, reset, show, groups: scan limits per root pattern (`:help scan`) |
| `mcp-permission` | `mcp-permission <tool>\|*read\|*write allow\|confirm\|deny` |
| `system` | exec, env, set-env, root-dir, roots, add-root, remove-root, home-dir, platform, user, hostname, short-pwd, busy, clipboard-get, clipboard-set |

Example:
```tcl
hook add file-save { build run }
keymap bind -tcl global C-b {build run}
editor goto 42
```

### Selection Manipulation & Filtered Hooks

Scripts can read and modify the editor selection:
```tcl
# Quote the current selection (C-c then q)
keymap bind global {C-c q} {
  set sel [editor get-selection]
  editor replace-selection "\"$sel\""
}
```

Hooks support optional `-filter` to fire only on matching input:
```tcl
# Auto-close brackets
hook add char-inserted -filter "(" { editor insert ")" }

# Format on idle
hook add idle { lsp format }

# Customize LSP server launch
hook add lsp-start -filter "rust" {
  lsp env rust CARGO_TARGET_DIR "/tmp/target"
}
```

## Multi-Root Workspace

Open multiple project directories in a single session. Each root gets a distinct color badge in the file tree and editor tabs.

```tcl
# Add roots via M-x or Tcl
system add-root /path/to/other/project
system remove-root /path/to/other/project
system roots   ;# returns newline-separated list
```

Features:
- File tree shows each root as a top-level expandable node with a colored badge
- Editor tabs show a colored dot indicating which root the file belongs to
- Git panel aggregates changes from all roots
- `grep <pattern>` searches every root (`-a` is accepted and changes nothing)
- Session persistence: roots are saved/restored with `.kairn.state`
- MCP: `workspace_roots` tool (list/add/remove), `search_project` supports `all_roots` parameter

## Environment Variables

| Variable | Description |
|----------|-------------|
| `KAIRN_MCP_SOCKET` | Set on start — MCP socket path for AI integration |
| `KAIRN_SUSPENDED` | Nesting guard (prevents running inside suspended session) |
| `SHELL` | Used for shell tabs |

## Claude Code

`M-x claude` runs Claude Code in a tools-panel tab (`Claude│0`, `Claude│review` with `--name`). Names, history (`kiro.history`), eviction (`kiro.evict`), rename and `--name=` completion work as for Kiro tabs. A tab is saved with its conversation after its first prompt and restored with `claude --resume`.

kairn starts Claude with its own files, kept next to the MCP socket and never written into the project or `~/.claude`: `--settings` (hooks), `--mcp-config` (kairn's MCP server) and `--append-system-prompt-file` (the agent SOP, `claude.sop`). Claude sends no terminal status signals, so the hooks report them: the tab shows working, waiting for approval (as soon as the permission prompt appears) and done, with the tool being run as its activity, and iTerm2 and notifications work as for Kiro. Your own `--resume`, `--continue` or `--session-id` replaces kairn's. Settings: `claude.cmd`, `claude.sop`. Design: `doc/f4-design/claude-code.md`.

## MCP Server

Exposes kairn state to Kiro AI via JSON-RPC over Unix socket. Tools:

- **Tabs**: list, close, get content
- **Files**: open, create, save
- **Editor**: read state (cursor, selection, diagnostics), edit buffer, insert text, set cursor, undo/redo
- **Terminal**: read content, send input
- **Build**: run build/test, get errors, diagnostics, search project (grep)
- **Diff**: revert hunk under cursor
- **Split**: create/close/focus/open/linked scroll
- **Todo**: add (including batch `add_subtree`), toggle, remove, move, promote/demote, notes
- **Git**: stage, unstage, commit
- **LSP**: start/restart/stop/timeout/args/status, hover/definition/references/rename/code-action
- **Scripting**: eval Tcl
- **Workspace**: list/add/remove roots, search across all roots
- **Messages**: read message log

Reading tools run; writing tools ask first (y/n in the status bar).
`mcp-permission` changes that per tool; `:help mcp` lists every tool.

## Tech Stack

Rust · txv (custom TUI framework) · crossterm · syntect · git2 · similar · rusticle (Tcl) · duir-core (todo)

External (in txv-widgets): vte · portable-pty · nucleo

## License

MIT
