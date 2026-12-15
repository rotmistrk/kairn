# kairn Feature Status & Development SOP

## Feature/Binding Status Table

### Key Bindings

| Key | Action | Status |
|-----|--------|--------|
| (any) | Bindings are data: `keymap bind/unbind/prefix/list/actions/classes`, live, in every view and the vim editor (task 019) | ✅ |
| j/k | Tree: navigate | ✅ |
| Enter | Tree: open file (stay in tree) / expand dir | ✅ |
| Right | Tree: open file + focus editor / expand dir | ✅ |
| h/j/k/l | Editor: vim movement | ✅ |
| w/b/e/0/$/^ | Editor: word/line motions | ✅ |
| gg/G | Editor: top/bottom | ✅ |
| Arrow keys | Editor: movement (normal + insert) | ✅ |
| PgUp/PgDn | Editor: page scroll | ✅ |
| i/a/o/O/I/A | Editor: enter insert | ✅ |
| Esc | Editor: exit insert/visual | ✅ |
| x/dd/dw/d$/D | Editor: delete | ✅ |
| cc/cw/c$/C | Editor: change | ✅ |
| yy/yw/y$/Y | Editor: yank | ✅ |
| p/P | Editor: paste | ✅ |
| u / Ctrl-R | Editor: undo/redo | ✅ |
| . | Editor: dot repeat | ✅ |
| v/V | Editor: visual mode | ✅ |
| /pattern | Editor: search forward | ✅ |
| ?pattern | Editor: search backward | ✅ |
| n/N | Editor: next/prev match | ✅ |
| count prefix | Editor: repeat motions | ✅ |
| :w | Editor: save | ✅ |
| :q / :q! | Editor: close | ✅ |
| :wq | Editor: save + close | ✅ |
| :e file | Editor: open file (Tab completion) | ✅ |
| :N | Editor: go to line N | ✅ |
| :s/pat/rep/ | Editor: substitute | ✅ |
| :set wrap/nowrap | Editor: toggle wrap | ✅ |
| :set list/nolist | Editor: toggle list mode | ✅ |
| :set number/nonumber | Editor: toggle line numbers | ✅ |
| :!command | Editor: run shell command | ✅ |
| :.!command | Editor: filter line through command | ✅ |
| F1 | Show help view | ✅ |
| F2 | Focus tree (left slot) | ✅ |
| F3 | Focus main (center slot) | ✅ |
| F4 | Focus tools (right slot) | ✅ |
| F5 | Zoom toggle | ✅ |
| F6 | Show messages view | ✅ |
| Ctrl-Q | Quit | ✅ |
| M-x / ≈ / : | Command mode (with completion) | ✅ |
| Ctrl-Shift-Left | Focus previous slot | ✅ |
| Ctrl-Shift-Right | Focus next slot | ✅ |
| Ctrl-Shift-Down | Dropdown tab picker | ✅ |
| Ctrl-Shift-Up | Terminal scroll mode toggle | ✅ |
| (kiro tabs) | `M-x kiro --name=NAME [--new]`: names are references to sessions. Open name: focus; closed name: resume its conversation; history of closed tabs (`kiro.history`), `--name=` completion, smallest free number for unnamed Kiro and Shell tabs, `kiro.evict`; a hook in the kairn agents reports the session id (doc/f4-design/kiro-session-persistence.md) | ✅ |
| (iTerm2) | Kiro tabs' state to iTerm2: progress bar, notifications while unfocused, `user.kairn_status`; tmux passthrough; focus forwarded to programs that ask (doc/f4-design/iterm2-status.md) | ✅ |
| (terminal signals) | Terminal tab badges from OSC signals: kiro state, progress, failed command, unread; notifications to the message ring (doc/f4-design/terminal-signals.md) | ✅ |

### Features

| Feature | Status | Notes |
|---------|--------|-------|
| File tree navigation | ✅ | Expand/collapse, open files |
| Vi editor (full) | ✅ | Motions, editing, visual, search, ex |
| Syntax highlighting | ✅ | syntect-based |
| Piece table buffer | ✅ | Undo/redo with grouping |
| Slotted desktop | ✅ | 4 slots, tabs, zoom, chrome |
| Dropdown tab picker | ✅ | LRU ordering, digit select |
| Composable status bar | ✅ | v-014 architecture |
| Mode indicator (NOR/INS/VIS) | ✅ | Right side of status bar |
| Position indicator (Ln/Col) | ✅ | Right side of status bar |
| Clock | ✅ | Right side, 60s interval |
| Git branch in status bar | ✅ | Reads .git/HEAD directly |
| Message view (F6) | ✅ | Bottom slot, scrollable |
| Welcome view | ✅ | Returns when center empty |
| One tab per file (no duplicates) | ✅ | Tabs are the record of open files (`open_files.rs`); canonical paths |
| Wide char rendering | ✅ | visual_positions in txv-core |
| Tab completion (:e, M-x) | ✅ | File paths + commands |
| AppSettings + EditorSettings | ✅ | 3-tier (global/defaults/instance); every config file can set them (project `.kairn/init.tcl` overrides) |
| Hook events | ✅ | All 15 events fire (`:help hooks`); pre-save edits are saved; path filter text for file events |
| Config file loading | ✅ | ~/.config/kairn/init.tcl (v-015 Phase 1) |
| Statusbar customization | ✅ | `statusbar show/hide/paging/verbosity` (task 019 phase 4) |
| Git status in tree | ✅ | Colors + filter modes |
| Real PTY shell tab | ✅ | VTE + exit detection + non-blocking writes |
| Kiro launch (M-x kiro) | ✅ | --agent=name option |
| Systematic tab names (Shell:N, Kiro:N) | ✅ | First available N |
| M-0..9 tab select | ✅ | In focused slot |
| Tab rename (M-x rename) | ✅ | Tool tabs only |
| Max 10 tabs + LRU eviction | ✅ | Respects can_close |
| Autosave | ✅ | 5-tick inactivity, configurable |
| Close protocol (can_close) | ✅ | Deny if dirty/running |
| OSC 52 clipboard + bracketed paste | ✅ | Yank → system clipboard |
| Panel resize (≠–) | ✅ | Alt+=/Alt+- |
| Suspend to shell (Ctrl-Z) | ✅ | Nesting guard |
| Peek screen (Ctrl-O) | ✅ | MC-style |
| Panic handler | ✅ | Restore terminal on crash |
| Tree auto-refresh | ✅ | Preserves expanded state |
| rusticle-tk | ✅ | Production-ready, 79 tests |
| LSP integration | ✅ | rust-analyzer, gopls, clangd, jdtls, pyright |
| :split / :vsplit | ✅ | Fully implemented |
| Session persistence | ✅ | Saves/restores open tabs on restart |
| MCP server (read tools) | ✅ | Tabs, terminal content, snapshots |
| MCP server (write tools) | ✅ | Commands, todo operations |
| Palette system (dark/light) | ✅ | AppPalette + ThemeState + config |
| Handler drain pattern | ✅ | Background task results |

### Known Bugs

| Bug | Status | Notes |
|-----|--------|-------|
| (none currently) | | |

### Test Coverage

935 tests passing (as of 2026-05-12). Pre-commit hook enforces: fmt, clippy -D warnings, 240 code line limit, all tests pass.

### Features to Port from Master — ✅ DONE

All critical features have been ported. Remaining low-priority items (region select + send,
template macros, two-chord keys) are tracked in BACKLOG.md.

## Development SOP

### Cycle

```
1. USER tests manually → reports issues + priority list
2. DEV writes failing tests for each issue (test-first)
3. DEV/AGENT implements fixes until tests pass
4. DEV verifies: cargo test --workspace (all pass)
5. DEV installs: cargo build --release && cp to kairn.f4
6. USER tests again → next cycle
```

### For each bug/feature:

```
1. Add to status table (this file)
2. Write failing test
3. Implement fix
4. Verify test passes
5. Update doc/example-init.tcl if the feature adds settings, keys, or color roles
6. Update status table: ❌ → ✅
7. Commit
```

### 240 CODE Lines Per File Rule

**Reason:** Keep cognitive load low. Each file should do ONE thing well. When you
can read the entire file without scrolling much, you understand it fully. This
also keeps context small for AI agents working on the code.

**What counts:** Only lines with actual code. Blank lines, comment-only lines
(`//`, `//!`, `///`, `/* */`, `*`) do NOT count. The pre-commit hook enforces this.

**SOP when a file exceeds 240 code lines:**

```
DO NOT:
- Collapse code (shorter variable names, cramming logic onto one line)
- Remove comments or documentation
- Use macros just to reduce line count

DO:
- Split the file CONCEPTUALLY into two or more files
- Each new file should have a clear, nameable responsibility
- Use mod.rs to re-export if needed for API stability

Examples:
- editor/mod.rs too long → split into editor/movement.rs, editor/editing.rs
- status_items.rs too long → split into status_items/key_label.rs, status_items/clock.rs
- desktop/mod.rs too long → split into desktop/tabs.rs, desktop/layout.rs, desktop/chrome.rs
```

**The test:** If you can't name the new file with a clear noun or verb phrase
that describes its single responsibility, you're splitting wrong.
