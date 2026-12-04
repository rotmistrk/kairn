# Kairn Tcl Scripting Reference

Kairn embeds a Tcl interpreter for configuration, automation, and extensibility.
Any M-x command that isn't a built-in is evaluated as Tcl.

The M-x command line (Alt-x) supports Tab completion and Up/Down history.
The editor `:` command line also has Tab completion and Up/Down history.

## Configuration

Scripts are loaded in order (later overrides earlier):

```
~/.config/kairn/init.tcl     Global settings (XDG path)
~/.kairn/config.tcl          User preferences (Tcl commands, hooks, bindings)
~/.kairn/plugins/*/init.tcl  Plugins (alphabetical order)
.kairn/init.tcl              Project-local overrides
```

The first file (`~/.config/kairn/init.tcl`) is loaded for application settings
(editor defaults, theme, layout). The remaining files are loaded by the Tcl
scripting engine for runtime commands, hooks, and keybindings.

Settings use `set variable value` syntax. See `doc/example-init.tcl` for all options.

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

The search runs in the background and reports every match. Its tab badge
shows elapsed time and matches/lines checked; Ctrl-C in the results tab
stops it, and closing the tab cancels it.

### keymap

| Command | Description |
|---------|-------------|
| `keymap bind <key> <command>` | Bind key to Tcl command |
| `keymap unbind <key>` | Remove key binding |

Key format: `ctrl+x`, `alt+x`, `F1`–`F12`, `ctrl+shift+x`, etc.

**Not implemented yet:** `keymap bind` and `keymap unbind` only show a
warning in the status bar. To change kairn's own keys, set the `keys.*`
variables (see `doc/example-init.tcl`), for example
`set keys.scroll "Ctrl-Shift-Up"` or `set keys.peek "Ctrl-o"`.

### hook

| Command | Description |
|---------|-------------|
| `hook add <event> ?-filter <pat>? <script>` | Register hook |
| `hook remove <event>` | Remove all hooks for event |
| `hook list ?<event>?` | List registered hooks |

Filter syntax variants:
- `hook add <event> -filter <pattern> <body>` — flag syntax
- `hook add <event> <filter> <body>` — positional syntax (2 args after event = filter + body)

Events: `file-save`, `file-open`, `file-close`, `build-done`, `tab-switched`, `startup`, `char-inserted`, `char-deleted`, `word-completed`, `idle`, `paste`, `mode-changed`, `selection-changed`, `lsp-start`.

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

Control: `set editor.incsearch true` (default) / `set noincsearch` in editor.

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

# Context-aware: test the current package
proc test-command {} {
    set file [editor current-file]
    set dir [file dirname $file]
    return "cargo test -p [file tail $dir]"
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

# Format on idle
hook add idle { lsp format }

# Customize LSP launch (set env vars, override args)
hook add lsp-start -filter "rust" {
    lsp env rust CARGO_TARGET_DIR "/tmp/kairn-target"
    lsp args rust rust-analyzer
}
```

## Key Bindings

Planned (`keymap bind` is not implemented yet, see above):

```tcl
# Bind Ctrl+Q to wrap selection in quotes
keymap bind ctrl+q {
    set sel [editor get-selection]
    editor replace-selection "\"$sel\""
}

# Bind Alt+G to grep selection
keymap bind alt+g {
    set word [editor get-selection]
    if {$word ne ""} { grep $word }
}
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

Enable auto-trigger (popup appears as you type):
```tcl
set autocomplete true
```
Or interactively: `:set autocomplete` / `:set noautocomplete`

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

| Variable | Default (dark) | Description |
|----------|---------------|-------------|
| `color.chrome.status_bar` | `"7 p:236"` | Status bar text/bg |
| `color.chrome.status_bar_modal` | `"15 p:18"` | Active modal (prefix key) bg |
| `color.chrome.bar` | `"7 0"` | Tab bar |
| `color.chrome.tab_focused` | `"14 4 bold"` | Focused tab |
| `color.chrome.tab_active` | `"0 rgb:c0c0c0 bold"` | Active tab |
| `color.chrome.scrollbar_track` | `"8"` | Scrollbar track |
| `color.chrome.scrollbar_thumb` | `"0 7"` | Scrollbar thumb |
| `color.popup.background` | `"15 0"` | Popup/dialog bg |
| `color.popup.border` | `"6 0"` | Popup border |
| `color.popup.selected` | `"15 4 underline"` | Popup selection |
| `color.interactive.cursor_focused` | `"0 4 underline"` | Focused cursor |
| `color.interactive.input_cursor` | `"0 7"` | Input cursor |
| `color.interactive.search_match` | `"0 3"` | Search highlight |

### App-Level Colors (fg only)

| Variable | Default | Description |
|----------|---------|-------------|
| `color.git.added` | `2` | Git added files |
| `color.git.modified` | `3` | Git modified files |
| `color.git.untracked` | `1` | Git untracked files |
| `color.diff.added` | `2` | Diff added lines |
| `color.diff.deleted` | `1` | Diff deleted lines |
| `color.editor.gutter` | `8` | Line number gutter |
| `color.diag.error` | `9` | Diagnostic errors |
| `color.tree.directory` | `14` | Directory names |
| `color.todo.done` | `8` | Completed todos |
| `color.todo.important` | `1` | Important todos |
