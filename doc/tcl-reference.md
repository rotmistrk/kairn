# Kairn Tcl Scripting Reference

Kairn embeds a Tcl interpreter for configuration, automation, and extensibility.
Any M-x command that isn't a built-in is evaluated as Tcl.

The interpreter is rusticle, a Tcl written in Rust. It has the core of Tcl
(`set`, `proc`, `if`, `foreach`, `while`, `for`, `switch`, `expr`, `string`,
`list`, `lindex`, `llength`, `lrange`, `lsearch`, `lsort`, `lappend`,
`split`, `join`, `format`, `dict`, `catch`, `try`, `error`, `return`,
`incr`, `append`, `puts`) but not yet `eval`, `uplevel`, `upvar`,
`global`, `variable`, `namespace`, `array`, `rename`, `subst`, `concat`,
`regexp`, `regsub`, `scan`, `apply`, `throw`, `lassign`, `linsert`,
`lreplace`, `lreverse`, `file`, `clock`, `after` or `exec` (use
`system exec`). An unknown command is an error ("invalid command name").

The M-x command line (Alt-x) supports Tab completion and Up/Down history.
The editor `:` command line also has Tab completion and Up/Down history.

## Configuration

Scripts are loaded in order, in one interpreter (later overrides earlier):

```
~/.config/kairn/init.tcl     Yours (XDG path)
~/.kairn/config.tcl          Yours too
.kairn/init.tcl              The project's
~/.kairn/plugins/*/init.tcl  Plugins, then the project's
.kairn/plugins/*/init.tcl    (.kairn/plugins); each set by name
```

Settings (`set variable value`), procs, hooks, `keymap` and `statusbar`
work in every file; a later file overrides an earlier one, so a project
can change a setting for itself (`set editor.tabstop 2` in its
`.kairn/init.tcl`). The settings are read when all files have run; a
plugin reloaded later changes its procs and hooks at once and its
settings at the next start. `doc/example-init.tcl` lists every setting.

A plugin is a directory with an `init.tcl`. Plugins load in name order; a
project plugin replaces a home plugin of the same name, a plugin whose
`init.tcl` changes is reloaded (its old procs removed first), and two
plugins defining the same proc are reported. An error in any file is
reported with the file and line, and loading goes on.

## Namespaces

### editor

| Command | Description |
|---------|-------------|
| `editor open <path> ?-line N? ?-col N?` | Open file |
| `editor save` | Save current file |
| `editor save-all` | Save all modified files |
| `editor close` | Close current tab |
| `editor undo` | Undo last edit |
| `editor redo` | Redo last undone edit |
| `editor goto <line> ?<col>?` | Jump to position (1-indexed) |
| `editor insert <text>` | Insert text at cursor |
| `editor search <pattern>` | Highlight search matches |
| `editor clear-highlight` | Clear search highlighting |
| `editor mark <a-z>` | Set a mark at the cursor |
| `editor jump-mark <a-z>` | Go to a mark |
| `editor set <option>` | Set an option of the focused editor, as `:set` does (`wrap`, `nonumber`, `scrolloff=5`, ...) |
| `editor get-selection` | Returns selected text |
| `editor replace-selection <text>` | Replace selection |
| `editor get-line ?<n>?` | Get line text (default: cursor line) |
| `editor delete-line ?<n>?` | Delete line |
| `editor replace-word <text>` | Replace word under cursor |
| `editor diff-revert` | Revert diff hunk at cursor |
| `editor current-file` | Returns current file path |
| `editor current-line` | Returns cursor line (1-indexed) |
| `editor current-col` | Returns cursor column (1-indexed) |
| `editor modified?` | Returns 1 if buffer is modified |
| `editor filetype` | Returns file extension |

### view

| Command | Description |
|---------|-------------|
| `view focus left\|center\|right` | Focus a panel |
| `view theme dark\|light\|auto\|toggle` | Set color mode |
| `view zoom` | Toggle maximize current panel |
| `view toggle-tree` | Show/hide file tree panel |
| `view toggle-tools` | Show/hide tools panel |
| `view layout` | Cycle layout mode (auto/wide/tall) |
| `view message <level> <origin> <text>` | Show message (level: info/warn/error) |
| `view status <text>` | Flash text in status bar |

### build

| Command | Description |
|---------|-------------|
| `build run ?<cmd>?` | Run build command |
| `build test ?<cmd>?` | Run test command |
| `build test-file` | Test current file |
| `build test-at-cursor` | Test function at cursor |
| `build next-error` | Jump to next diagnostic |
| `build prev-error` | Jump to previous diagnostic |

### lsp

| Command | Description |
|---------|-------------|
| `lsp hover` | Show hover information |
| `lsp definition` | Go to definition |
| `lsp references` | Find all references |
| `lsp rename <new-name>` | Rename symbol |
| `lsp format` | Format document |
| `lsp start ?<pattern>?` | Start LSP server (pattern matches server name) |
| `lsp restart ?<pattern>?` | Restart LSP server |
| `lsp stop ?<pattern>?` | Stop LSP server |
| `lsp timeout <pattern> ?<secs>?` | Get/set LSP timeout |
| `lsp args <pattern> <command>` | Override LSP server command |
| `lsp env <pattern> <key> <value>` | Set environment variable for LSP server |

In a config file (they are read with the settings):
`lsp-server <lang> <cmd> ?<args>...?` sets the server command of a
language, and `lsp-disable <lang>` turns its server off.

### git

| Command | Description |
|---------|-------------|
| `git stage <file>` | Stage a file |
| `git unstage <file>` | Unstage a file |
| `git untrack <file>` | Untrack a file |
| `git commit <message>` | Commit with message |
| `git blame` | Show blame annotations |
| `git noblame` | Hide blame annotations |
| `git log` | Show git log |
| `git base <commit> [repo]` | Baseline the Git panel for one repository (found by commit when not given) |
| `git base` | Clear every baseline |
| `git diff` | Show diff for current file |

### todo

Paths are dot-separated indices (e.g., `0.2.1` = first item → third child → second grandchild).

| Command | Description |
|---------|-------------|
| `todo add <text> ?-parent <path>?` | Add item (sibling after path, or top-level) |
| `todo remove <path>` | Remove item |
| `todo complete <path>` | Toggle completion |
| `todo toggle-important <path>` | Toggle important flag |
| `todo edit <path> <text>` | Rename item |
| `todo swap <path> up\|down` | Reorder within siblings |
| `todo promote <path>` | Decrease nesting (move up a level) |
| `todo demote <path>` | Increase nesting (make child of previous sibling) |
| `todo list` | Reserved (tree panel shows todos) |

### split

| Command | Description |
|---------|-------------|
| `split vsplit ?<file>?` | Create vertical split |
| `split hsplit ?<file>?` | Create horizontal split |
| `split close` | Close split (keep focused pane) |
| `split focus` | Cycle focus between panes |
| `split open <path>` | Open file in other pane |
| `split linked ?<bool>?` | Get/set linked scroll |
| `split direction` | Returns current split direction |
| `split vertical ?<file>?` | Alias for `split vsplit` |
| `split horizontal ?<file>?` | Alias for `split hsplit` |
| `split only` | Alias for `split close` |

### grep

| Command | Description |
|---------|-------------|
| `grep <pattern>` | Search all workspace roots, open a results tab |
| `grep -a <pattern>` | Same (all roots is the default; `-a` is accepted) |
| `grep -i <pattern>` | Case-insensitive search |
| `grep -w <pattern>` | Word-boundary match |
| `grep -F <pattern>` | Fixed string (no regex) |

Flags combine (`grep -i -w reorder`); the words after the flags are the
pattern, as in M-x grep.

The search runs in the background and reports every match. Its tab badge
shows elapsed time and matches/lines checked; Ctrl-C in the results tab
stops it, and closing the tab cancels it.

### keymap

Key bindings are data: every key of the status bar and workspace (class
`global`) and of the views (`tree`, `csv`, `struct`, `todo`, `git`, `log`,
`results`, `problems`, `messages`, `help`, `clipboard`, `diff`, `replace`,
`welcome`, `terminal` for a terminal tab's scroll mode, the vim editor's
`editor.normal`, `editor.insert`, `editor.visual`, and `md-table.normal`,
`md-table.insert` inside a rendered Markdown table) is looked up in a
live table. In the editor a count (`3j`) and `"x` (register) are built in;
unbound characters in insert mode are typed. Class `terminal` binds only its
scroll actions: outside scroll mode every key is the program's input. A change applies at once, without a restart, and shows in the
help (`:help keys`, `:help keymap`, and `:help <class>` for each class) and the status bar labels.

| Command | Description |
|---------|-------------|
| `keymap bind ?-tcl? <class> <keys> <target> ?-label TEXT? ?-short TEXT?` | Bind keys in a class |
| `keymap unbind <class> <keys>` | Remove a binding |
| `keymap prefix <class> <keys> ?-id ID? ?-label TEXT? ?-short TEXT? ?-priority N?` | Name a key prefix (for the status bar) |
| `keymap list <class>` | Current bindings: `{keys target ?label ?short??} ...` |
| `keymap actions <class>` | What can be bound: `{name help} ...` |
| `keymap classes` | `global tree csv struct todo ...` |

Keys: one key or a sequence separated by spaces (`C-w s`). Every common
spelling works: `C-x`, `Ctrl-x`, `ctrl+x`, `^x`; `M-x`, `Alt-x`, `Meta+x`;
`S-Up`, `Shift+Up`; named keys in any case (`F5`, `PgDn`, `Esc`, `Space`,
`Enter`); single characters (`G`, `-`, `$`). Shift is part of a character
(`S-g` is `G`). Lists and the help print `C-x`, `M-x`, `S-Up`. Keys that
are Tcl syntax need braces: `{;}`, `{[}`, `{$}`, `{"}`.

Target, resolved when you bind (an error says why it cannot run):

1. an action of the class (`keymap actions csv`); `global` actions are the
   registered commands and take an optional number (`focus-panel 0`);
2. an M-x command line (`build`, `help csv`);
3. a Tcl command or proc (define the proc first).

A body with several lines or commands is a Tcl script. `-tcl` runs Tcl even
when an action or M-x command has the same name.

Labels (`-label`) are what the status bar shows for a key: `%k` is the
key (only the keys still to press while a sequence is typed), `%c` the
command, `%%` a percent sign, `~…~` highlighted (`~~` a tilde). `-short`
is the compact form (`~%k~:B` for `~%k~:Build`), shown when the bar is
narrow or `statusbar verbosity compact` is set. A prefix gets its labels
and priority with `keymap prefix`; `-id` names it for the status bar.
Labels go with their binding: rebinding without them or unbinding drops
them.

Global keys run before the view's: binding a view key whose first key is
a global key works but warns that it is never reached. Exception: a view
key marked local runs first while its class is active (by default, C-p in
`editor.insert` completes instead of finding a file).

The `keys.*` settings are shorthands for `keymap bind global` (they move
the default key of their action); `keys.subpanel_focus` moves the whole
`C-w` menu.

Errors are Tcl errors: from M-x they show in the status bar and messages;
from `init.tcl` they are reported with the file and kairn starts anyway.

### statusbar

`keymap` owns the keys and labels; `statusbar` only says which commands
and prefixes the status bar shows. Each one shows with the key it is bound
to now, and only while its class is active (`global`, or the class of the
focused view: `M-f:File` shows while the file tree has the focus).

| Command | Description |
|---------|-------------|
| `statusbar show <name> ?-priority N? ?-label TEXT? ?-short TEXT? ?-solo?` | Show a command or prefix id (replaces an entry of that name) |
| `statusbar hide <name>` | Stop showing it |
| `statusbar list` | The entries, as `statusbar show` words: `{help -priority 6 -label ~%k~:Help} ...` |
| `statusbar clear` | Show nothing |
| `statusbar paging ?-key KEY? ?-every DURATION?` | How an opened menu pages (`2s`, `500ms`); `statusbar paging off` |
| `statusbar verbosity ?auto\|expanded\|compact\|abbr?` | Label forms on the bar; no word: the current one |

A name is a command (`*` matches any text: `focus-*`) or the `-id` of a
`keymap prefix`, or an M-x command line a key runs (`build`). The label
is the entry's `-label`, else the binding's (`keymap bind -label`), else
`~%k~:%c` (a prefix: `~%k~…`); the short one likewise, else the long one.
A higher `-priority` keeps its long label longer on a narrow bar; a
listed prefix takes the priority of its `keymap prefix` when the entry
gives none.

Each label has three forms: long (`~F1~:Help`), short (`-short`) and the
keys alone (`~F1~`; a prefix `~C-w~…`). With `statusbar verbosity auto`
(the default) a bar that is too narrow shortens the lowest-priority label
first, one form at a time, and hides labels only when all are keys only.
`expanded`, `compact` or `abbr` show every label in that form and hide
the lowest priorities when they do not fit. An opened menu always has
the long labels.

Two or more shown commands under the same prefix fold into it (`C-w s`
and `C-w v` show as `C-w…`), and so does every command under a listed
prefix. `-solo` keeps a command on its own (`C-w o:close-other`).

While a sequence is typed, the bar shows what can follow, `%k` being the
keys still to press. A listed prefix opens as a menu of all its keys
(`win:  s:split-h  v:split-v ...`); otherwise only the shown commands
under it appear, or all of its keys when none is shown. A menu wider
than the bar ends with `+N…` and turns its pages every 2 seconds by
default. `statusbar paging -key KEY` pages on that key instead,
`-every` sets the interval (both can be given), and `off` stops paging.
Each `statusbar paging` replaces both settings.

The default bar: `help`, `zoom`, `messages`, `quit`, the `win` prefix
(`C-w…`, opens as a `win:` menu), and the view keys `file` (tree `M-f`),
`progress`, `pause`, `priority-up`, `loe-up` (todo). While a prompt (M-x,
find file) is open, the labels shrink to make room for it, dropping the
lowest priorities first.

```tcl
# The window menu as "C-w:Win", and a build key next to it
statusbar show win -label {~%k~:Win}
keymap bind global F9 build -label {~%k~:Build}
statusbar show build -priority 7

# close-other on its own, beside the folded C-w menu
statusbar show close-other -solo

# Page a long menu with C-n, and every 2 seconds
statusbar paging -key C-n -every 2s

# Fewer labels, and short ones
statusbar hide zoom
statusbar show help -label {~%k~:Help} -short {~%k~:?}
statusbar verbosity compact
statusbar list
```

### hook

| Command | Description |
|---------|-------------|
| `hook add <event> ?-filter <pat>? <script>` | Register hook |
| `hook remove <event>` | Remove all hooks for event |
| `hook list ?<event>?` | List registered hooks |

Filter syntax variants:
- `hook add <event> -filter <pattern> <body>` — flag syntax
- `hook add <event> <filter> <body>` — positional syntax (2 args after event = filter + body)

| Event | When | Filter text |
|-------|------|-------------|
| `pre-save` | Before a file is saved (`:w`, M-x save, `editor save`); what its script changes is saved | the file's path |
| `file-save` | After a file is saved | the file's path |
| `file-open` | A file was opened in a tab (any way, also at startup) | the file's path |
| `file-close` | A file's tab was closed | the file's path |
| `tab-switched` | The focused tab changed | its file's path, else its title |
| `build-done` | A build or test run ended | `ok`, `failed` or `stopped` |
| `startup` | Once, when kairn is up | none |
| `char-inserted` | A character was typed in insert mode | the character |
| `char-deleted` | A character was deleted (Backspace, Delete) | the character (a newline at a line end) |
| `word-completed` | A word was typed, then a character that is not part of a word | the word |
| `idle` | No key was pressed for N milliseconds; once per pause | `-filter N` is the time (default 1000) |
| `paste` | Text was pasted (terminal paste, M-x paste) | the text |
| `mode-changed` | The editor mode changed | `normal`, `insert`, `replace`, `visual`, `visual-line`, `visual-block`, `command`, `search` |
| `selection-changed` | The selection changed (entering, moving in, leaving a visual mode) | `visual`, `visual-line`, `visual-block`; `""` when it ended |
| `lsp-start` | An LSP server starts | the language |

A filter is a glob (`*`, `?`) matched against the whole filter text, so a
path filter is `*.rs` or `*/main.rs`. A hook that fails is reported in
the status bar and the messages.

### system

| Command | Description |
|---------|-------------|
| `system exec <cmd>` | Run shell command, return stdout |
| `system env <var>` | Get environment variable |
| `system set-env <var> <val>` | Set environment variable |
| `system root-dir` | Returns project root directory |
| `system roots` | Returns all workspace roots (newline-separated) |
| `system add-root <path>` | Add workspace root directory |
| `system remove-root <path>` | Remove workspace root |
| `system home-dir` | Returns user home directory |
| `system platform` | Returns OS name |
| `system clipboard-get` | Read system clipboard |
| `system clipboard-set <text>` | Write to system clipboard |
| `system user` | Returns current username |
| `system hostname [n]` | Returns hostname; n=1 for first component only |
| `system short-pwd [max]` | Project root with ~ substitution, smart-truncated to max chars |
| `system busy` | Returns `*` if kiro sessions active, empty otherwise |

### mcp-permission

| Command | Description |
|---------|-------------|
| `mcp-permission <tool> allow\|confirm\|deny` | What an MCP tool may do: run, ask first (y/n in the status bar), or refuse |
| `mcp-permission *read <permission>` | The default for reading tools (default: `allow`) |
| `mcp-permission *write <permission>` | The default for writing tools (default: `confirm`) |

```tcl
mcp-permission eval_tcl deny
mcp-permission *write allow
```

`:help mcp` lists every tool and marks the writing ones.

## Navigation & Search

### Fuzzy File Finder (Ctrl+P)

Press `Ctrl+P` to open the fuzzy file finder. Type path fragments to filter
project files (respects `.gitignore`). Enter opens the selected file.
Esc cancels. Results ranked by path length (shorter = tighter match).

### Incremental Search

`/` enters search mode. With `incsearch` enabled (default), the cursor jumps
to the first match as you type. Backspace is "elastic" — deleting characters
moves the cursor back toward where you started.

- Enter: finalize search, `n`/`N` navigate matches
- Esc: cancel search, cursor returns to original position
- Backspace to empty: cursor returns to origin

It is an editor option, on by default: `:set noincsearch` / `:set incsearch`
in an editor (or `editor set noincsearch` from Tcl).

### Scrolloff

The cursor stays at least N lines from the viewport edge when scrolling or
jumping. Default: 3 lines. Configurable:

```tcl
set editor.scrolloff 5
```

Or per-buffer: `:set scrolloff=5`

### Ephemeral Highlights

When navigating via Problems panel, grep results, `gd`, `gr`, etc., the target
line receives a transient background highlight. It disappears on the first
keypress in the editor. This provides visual orientation after a jump.

## Build/Test/Run Overrides

Define Tcl procs to replace the auto-detected build commands. If the proc returns
a non-empty string, it replaces the default. Return `""` to fall back to auto-detection.

| Proc name | Overrides |
|-----------|-----------|
| `build-command` | `:build` / M-x build |
| `test-command` | `:test` / M-x test |
| `run-command` | `:run` / M-x run |

```tcl
# Global override in ~/.kairn/config.tcl
proc build-command {} { return "make -j8" }

# Project-specific in .kairn/init.tcl
proc test-command {} {
    set file [editor current-file]
    if {[string match "*.go" $file]} {
        return "go test ./..."
    }
    return ""  ;# fall back to auto-detect
}

# Context-aware: run the whole workspace's tests for files under crates/
proc test-command {} {
    if {[string match "*/crates/*" [editor current-file]]} {
        return "cargo test --workspace"
    }
    return ""
}
```

Project `.kairn/init.tcl` loads after global config, so project procs override global ones.

## Hooks

Hooks fire on editor events. Use `-filter` to match specific triggers:

```tcl
# Auto-close brackets
hook add char-inserted -filter "(" { editor insert ")" }
hook add char-inserted -filter "{" { editor insert "}" }

# Expand abbreviations
hook add word-completed -filter "todo" {
    editor replace-word "// TODO(user): "
}

# Customize LSP launch (set env vars, override args)
hook add lsp-start -filter "rust" {
    lsp env rust CARGO_TARGET_DIR "/tmp/kairn-target"
    lsp args rust rust-analyzer
}
```

## Key Bindings

```tcl
# F9 runs an M-x command; the status bar label shows "F9:Build"
keymap bind global F9 build -label {~%k~:Build}

# The C-w window menu, named for the status bar
keymap prefix global C-w -id win -label {~%k~:Window} -priority 8

# C-c g greps the selected word: a script
keymap bind global {C-c g} {
    set word [editor get-selection]
    if {$word ne ""} { grep $word }
}

# An electric pair: ( types () in insert mode
keymap bind editor.insert ( {editor insert "()"}

# Q deletes the line; dd does nothing any more
keymap bind editor.normal Q delete-line
keymap unbind editor.normal {d d}

# In tables, x sorts and s no longer does
keymap bind csv x sort
keymap unbind csv s

# n and p move in the file tree (j and k do by default)
keymap bind tree n down
keymap bind tree p up

# A proc, preferred over a kairn command of the same name
proc save-all-and-build {} { editor save-all; build run }
keymap bind -tcl global F8 save-all-and-build

# What can be bound, and what is bound
keymap actions tree
keymap list global
```

## Project Root Override

Define a `project-root` proc to override automatic root detection:

```tcl
proc project-root {path} {
    if {[string match "*/monorepo/*" $path]} {
        return "/home/user/monorepo"
    }
    return ""
}
```

## MCP Integration

The `eval_tcl` MCP tool allows AI agents to execute any Tcl command:

```json
{"name": "eval_tcl", "arguments": {"script": "editor goto 42"}}
```

This makes the entire Tcl API available to AI without needing dedicated MCP tools for every operation.

## Completion

### LSP Completion (Editor)

| Key | Action |
|-----|--------|
| Ctrl+N | Trigger completion popup |
| ↓ / ↑ | Navigate items |
| Enter / Tab / → | Accept selected item |
| Esc | Dismiss popup |
| Typing | Filters items by prefix; auto-hides on 0 matches |

Auto-trigger (the popup appears as you type) is an editor option, off by
default: `:set autocomplete` / `:set noautocomplete`.

### Command Line Completion

Both `:` and M-x command lines support Tab completion:
- Tab: auto-complete or show dropdown if multiple matches
- In dropdown: type to filter, Enter to accept, Esc to cancel

### File Finder (Ctrl+P / Ctrl+T)

- Ctrl+P: fuzzy file search
- Ctrl+T: symbol search
- Type to filter, Enter to open

## LSP Preamble

The Tcl LSP (`rusticle-lsp`) needs to know which commands exist to avoid false
"unknown command" diagnostics. Two mechanisms provide this:

### Project Prelude (--prelude)

Kairn passes `--prelude .kairn/prelude.tcl` when starting the LSP. This file
contains stub `proc` declarations for all kairn bridge commands:

```tcl
# .kairn/prelude.tcl
proc editor {subcmd args} {}
proc view {subcmd args} {}
proc build {subcmd args} {}
# ... etc
```

The LSP evaluates these stubs at startup so it recognizes `editor`, `view`, etc.
as valid commands. The stubs have no implementation — they only suppress diagnostics
and enable completion.

### Shebang Discovery (--lsp-preamble)

For standalone Tcl scripts with a shebang (e.g. `#!/usr/bin/env rusticle-tk`),
the LSP automatically discovers commands by running:

```
<interpreter> --lsp-preamble
```

The interpreter outputs its command stubs to stdout (one `proc name {args} {}`
per line). Results are cached per interpreter for the LSP session lifetime.
If the command fails or times out (2s), an empty preamble is cached.

To support this in your own Tcl-based tool, add a `--lsp-preamble` flag that
prints proc stubs for all custom commands your tool registers.

## Color Configuration

Chrome and framework colors use `"fg bg [attrs]"` format:

| Component | Description |
|-----------|-------------|
| `fg` / `bg` | `0-15` (ansi), `p:N` (palette 0-255), `rgb:RRGGBB` |
| `attrs` | `bold`, `italic`, `underline`, `dim` (space-separated) |

### Chrome Variables

Defaults are the dark theme's (`theme.mode`); `-` means none.

| Variable | Default (dark) | Description |
|----------|---------------|-------------|
| `color.chrome.status_bar` | `"7 p:236"` | Status bar text/bg |
| `color.chrome.status_bar_modal` | `"15 p:18"` | Active modal (prefix key) bg |
| `color.chrome.bar` | `"7 0"` | Tab bar |
| `color.chrome.tab_focused` | `"14 4 bold"` | Focused tab |
| `color.chrome.tab_active` | `"0 rgb:c0c0c0 bold"` | Active tab |
| `color.chrome.scrollbar_track` | `"8"` | Scrollbar track |
| `color.chrome.scrollbar_thumb` | `"0 7"` | Scrollbar thumb |
| `color.chrome.status_question` | fg 11, bold | A y/n question in the status bar |
| `color.chrome.status_highlight` | fg 15, bold | Its highlighted words; tree matches |
| `color.popup.background` | `"15 0"` | Popup/dialog bg |
| `color.popup.border` | `"6 0"` | Popup border |
| `color.popup.selected` | `"15 4 underline"` | Popup selection |
| `color.interactive.cursor_focused` | bg 4, underline | Focused cursor |
| `color.interactive.input_cursor` | `"0 7"` | Input cursor |
| `color.interactive.search_match` | bg `rgb:444400` | Search highlight |

A value sets the foreground, then the background (none: the terminal's)
and attributes: `"11 0 bold"`.

### App-Level Colors (fg only)

A number, an ANSI color 0-255.

| Variable | Default | Description |
|----------|---------|-------------|
| `color.git.added` | `2` | Git added files |
| `color.git.modified` | `12` | Git modified files (light theme: `4`) |
| `color.git.untracked` | `1` | Git untracked files |
| `color.git.ignored` | `8` | Git ignored files |
| `color.git.conflict` | `5` | Git conflicts |
| `color.diff.added` | `2` | Diff added lines |
| `color.diff.deleted` | `1` | Diff deleted lines |
| `color.diff.fold` | `8` | Diff folded (unchanged) lines |
| `color.editor.gutter` | `8` | Line number gutter |
| `color.editor.list_chars` | `8` | `:set list` characters |
| `color.diag.error` | `1` | Diagnostic errors (underlined) |
| `color.diag.warning` | `3` | Diagnostic warnings |
| `color.diag.info` | `6` | Diagnostic information |
| `color.diag.hint` | `8` | Diagnostic hints |
| `color.tree.directory` | `14` | Directory names (light theme: `4`) |
| `color.todo.normal` | `7` | Open todos |
| `color.todo.done` | `8` | Completed todos |
| `color.todo.important` | `1` | Important todos |
| `color.msg.error` | `9` | Error messages |
| `color.msg.warning` | `11` | Warnings |
| `color.msg.info` | `7` | Information |
| `color.msg.debug` | `8` | Debug messages |
