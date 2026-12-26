# kairn configuration — ~/.config/kairn/init.tcl
# Tcl syntax. Only set what you want to change; defaults apply for the rest.
#
# Every config file can hold all of it: settings, procs, hooks, key
# bindings, status bar entries. They run in this order in one interpreter,
# a later one overriding an earlier one: this file, ~/.kairn/config.tcl,
# the project's .kairn/init.tcl (a project can set `editor.tabstop` for
# itself), then the plugins (~/.kairn/plugins/*/init.tcl and
# .kairn/plugins/*/init.tcl, by name). Settings are read when all have run.
# Every setting kairn reads is listed here (tests/doc_completeness.rs).

# ─── Theme ───────────────────────────────────────────────────────────────────
# Mode: "auto" (detect from terminal), "dark", or "light"
set theme.mode "auto"

# Syntax highlighting theme (syntect theme names)
# set theme.syntax_dark "base16-eighties.dark"
# set theme.syntax_light "base16-ocean.light"

# Glyph style: "auto" (detect from terminal), "ascii", "utf", or "nerd"
# set theme.glyphs "auto"

# ─── Editor ──────────────────────────────────────────────────────────────────
set editor.wrap false
set editor.list false
set editor.number true
set editor.tabstop 4
# set editor.rainbow true       ;# colored bracket pairs (default: true)
# set editor.guides true        ;# indent guide lines (default: true)
# set editor.gutter-signs true  ;# git change / diagnostic signs in the gutter (default: true)

# ─── Markdown ────────────────────────────────────────────────────────────────
# Pipe tables in .md files: "rendered" (default) draws them with frames and
# wraps long cells inside their columns; "raw" shows the plain text. The file
# is the same either way. `:md-tables [raw|rendered]` switches one tab.
# set md.tables rendered
# Narrowest a text column shrinks to when a table is wider than the pane
# (default 14). Number columns never shrink. A table that still does not
# fit scrolls sideways with the cursor.
# set md.table-min-col 14
# Diagram blocks (```mermaid with sequenceDiagram): "rendered" (default) draws
# them as pictures, "raw" shows the text. `:md-diagrams [raw|rendered|flip]`
# switches one tab; M-d (or Enter on a picture) opens the one under the cursor.
# set md.diagrams rendered

# ─── Scan limits ─────────────────────────────────────────────────────────────
# What kairn skips and how deep it looks, per root pattern (`:help scan`,
# `:scan show`). Built in: ~ skips Library, caches, node_modules, ...;
# / and /home read one level; elsewhere build junk is skipped.
# scan add * -ignore @build              ;# also skip build/ dist/ out/
# scan del ~ -ignore Music               ;# built-in entries can be removed
# scan set ~/work/** -repos-depth 4 -poll 5s

# ─── File Tree ───────────────────────────────────────────────────────────────
# File/dir icons require a Nerd Font (https://www.nerdfonts.com/).
# set tree.icons true            ;# show Nerd Font icons in file tree (default: false)

# Cursor shapes per mode: bar, block, underline, software, none
set editor.cursor_insert bar
set editor.cursor_normal software
set editor.cursor_command software

# Auto-completion as you type (default: off) is an editor option, not a
# setting: `:set autocomplete` / `:set noautocomplete` in an editor.

# NOTE: editor.autosave and editor.autosave_delay are not yet configurable via Tcl.

# Autosave of tables and trees (not text editors), each set apart:
# a CSV/TSV tab in table mode, and a JSON/JSONC/JSONL tree. Off by default,
# because each save rewrites the whole file. A tab that has been unsaved for
# the delay (seconds, at least 1, default 5) is written; a failed write is
# reported once and retried after another delay. With it on, closing the tab
# saves instead of asking. A :select result on screen holds the write back.
# set csv.autosave true
# set csv.autosave-delay 5
# set json.autosave true
# set json.autosave-delay 5


# ─── Terminal ────────────────────────────────────────────────────────────────
set terminal.scrollback 2000
# Lines reserved at bottom for live output when scrolling back (default: 3)
# 0 = simple freeze (no split view), >0 = split view with gap indicator
# set terminal.cursor-area 3
# Seconds before terminal is considered idle (default: 3)
# set terminal.idle-timeout 3
# Close a terminal tab when its program exits (default: false). Off, the tab
# stays and its badge shows ● (Kiro tabs: ● exited).
# set terminal.auto-close-on-exit false
# Tell iTerm2 what the Kiro tabs do: progress bar (yellow when one waits for
# you), notifications while kairn is not focused, and the status variable
# user.kairn_status. "auto" (default) when kairn runs in iTerm2; "on"; "off".
# Inside tmux it needs: set -g allow-passthrough on; set -g focus-events on
# set terminal.iterm2 auto
# Full-screen programs (vim, less, htop) get their own screen; the shell's
# screen comes back when they exit and their lines stay out of the scroll
# history. Each kind of terminal tab has its own switch (default: on):
# shell tabs, kiro tabs, and tabs that run a command (M-x run).
# set terminal.alt-screen on
# set kiro.alt-screen on
# set run.alt-screen on
# Kiro sessions (M-x kiro): the command as a Tcl list, and the arguments a
# restored session adds — the first one, and every other one.
# set kiro.cmd %[kiro-cli, chat]
# set kiro.resume-first %[--resume]
# set kiro.resume-rest %[--resume-picker]
# How restored Kiro tabs find their conversation: "ids" (default) resumes each
# tab's own session (kairn learns the id from a hook in the kairn agents),
# "first" uses kiro.resume-first / kiro.resume-rest as above, "none" adds nothing.
# set kiro.restore ids
# Closed Kiro tabs kept for reopening by name (M-x kiro --name NAME), newest first.
# set kiro.history 50
# Restored Kiro tabs start Kiro when you first use them (on, default); off
# starts them all when kairn starts. Either way a session Kiro no longer has
# starts a new conversation, and one still open in another process is retried.
# set kiro.lazy-restore on
# Kiro tabs write their state before the badge: "word" (default) shows
# Kiro│review│<Kiro's title>│working ◐; "glyph" shows only the badge, as
# other terminal tabs.
# set kiro.tab-status word
# With each prompt, tell Kiro which file and line you are at (the active
# editor, its cursor and selection, the git branch). Off by default.
# set kiro.context off
# A full tools panel (tabs.max) closes its least recently used tab. For a running
# Kiro tab: "ask" (default) asks first, like any terminal; "close" closes it at
# once (it can be reopened by name).
# set kiro.evict ask
# Claude Code (M-x claude [--name NAME] [--new] [claude options]). Tabs are named
# like Kiro's, are restored after a restart (claude --resume ID) and show their
# state from Claude's hooks. History size and eviction follow kiro.history and
# kiro.evict. The command to run, as a list:
# set claude.cmd %[claude]
# Give Claude kairn's agent SOP (an appended system prompt; nothing is written
# into the project or ~/.claude):
# set claude.sop on
# PgUp/PgDn in a terminal outside scroll mode: "app" sends them to the
# program (default), "scroll" scrolls kairn's history instead.
# set terminal.pageup app
# Scroll mode on/off in a terminal tab (default: Ctrl-Shift-Up). In scroll
# mode: Up/Down a line, PgUp/PgDn a page, Home/End oldest/newest, Esc leaves.
# With terminal.cursor-area > 0 typing goes to the program and scroll mode
# stays; with 0, typing leaves scroll mode.
# set keys.scroll "Ctrl-Shift-Up"
# Peek at the terminal under kairn (M-x peek) has no default key; to bring
# Ctrl-O back:
# set keys.peek "Ctrl-o"

# Close a file's tab when the file is deleted on disk (default: true).
# A tab with unsaved changes stays open either way, with a warning;
# with false every such tab stays open and :w writes the file again.
# set editor.close-on-delete true

# Shell tabs auto-update their title from the terminal's OSC title
# (set by shell prompt hooks, e.g. \e]0;~/projects\a). Format: "Shell:<title>"

# ─── Layout ──────────────────────────────────────────────────────────────────
# Auto-switch thresholds (terminal width in columns):
#   wide-threshold: switch from tall to wide when width >= this (default: 300)
#   tall-threshold: switch from wide to tall when width <= this (default: 200)
# set layout.wide-threshold 300
# set layout.tall-threshold 200

# ─── Tabs ────────────────────────────────────────────────────────────────────
set tabs.max 10

# ─── Limits ──────────────────────────────────────────────────────────────────
# Non-negative integers. A bad value is logged and the default is used.
#
# Undo history kept by each CSV table / JSON tree view, in MiB (default: 128).
# The oldest steps go first; the newest step is always kept, so 0 means
# one undo step.
# set undo.memory-mb 128
#
# JSON / CSV files larger than this (MiB) open as plain text instead of a
# tree or table view (default: 10).
# set structured.max-file-mb 10
#
# Log tab: commits loaded at first, and added by each `m` (defaults: 200, 400).
# set git.log-page 200
# set git.log-more 400
#
# MCP search_project (used by agents):
#   search-wait-ms  how long a call waits for the search to finish before
#                   replying with partial results and a task_id (default: 3000)
#   search-limit    matches per reply when the caller gives no limit (default: 500)
#   search-tasks    unread searches kept; starting another drops the oldest
#                   and stops it (default: 8)
# set mcp.search-wait-ms 3000
# set mcp.search-limit 500
# set mcp.search-tasks 8
# Scripts agents run with eval_tcl stop after this many commands or this
# much time (an endless loop from an agent cannot freeze kairn).
# set mcp.eval-commands 1000000
# set mcp.eval-ms 2000

# ─── Clock ───────────────────────────────────────────────────────────────────
# Status bar clock update interval in seconds (0 = disabled)
set clock.interval 60

# ─── Build / Run / Test ──────────────────────────────────────────────────────
# Build commands are auto-detected from Cargo.toml / Makefile / package.json.
# Override in .kairn/init (plain text, not Tcl):
#   build = make -j8
#   test = make check
#   test-file = cargo test --lib {file}
#
# Tcl override: define a proc to replace the auto-detected command.
# If the proc returns non-empty, it replaces the default. Return "" to fall back.
#
# proc build-command {} { return "make -j8" }
# proc test-command {} { return "cargo test --workspace" }
# proc run-command {} { return "./target/debug/myapp" }
#
# Project-specific overrides go in .kairn/init.tcl:
# proc build-command {} {
#     set file [editor current-file]
#     if {[string match "*.go" $file]} { return "go build ./..." }
#     return ""  ;# fall back to auto-detect
# }

# ─── Git Panel Keys ──────────────────────────────────────────────────────────
set git.stage "s"
set git.unstage "u"
set git.untrack "x"
set git.commit "c"

# ─── Status Bar Keys (visible labels) ────────────────────────────────────────
set keys.help "F1"
set keys.tree "F2"
set keys.main "F3"
set keys.term "F4"
set keys.zoom "F5"
set keys.messages "F6"
set keys.quit "ctrl+q"

# ─── Subpanel Keys (split pane navigation) ───────────────────────────────────
set keys.subpanel_focus "Ctrl-w"
set keys.subpanel_move "Ctrl-Alt-w"
set keys.subpanel_grow "Ctrl-Alt-="
set keys.subpanel_shrink "Ctrl-Alt--"

# ─── Key Bindings ────────────────────────────────────────────────────────────
# Every key of the status bar and workspace (class global) and of the views
# (tree csv struct todo git log results problems messages help clipboard diff
# replace welcome terminal editor.normal editor.insert editor.visual
# md-table.normal md-table.insert) can be rebound; a change applies at once. :help <class>
# lists a class's keys. Keys that are Tcl syntax need braces: {;} {[} {$}
# See doc/tcl-reference.md (keymap) and, in kairn, M-x keymap list global.
#   keymap bind ?-tcl? <class> <keys> <action|M-x command|Tcl script>
#   keymap unbind <class> <keys>
#   keymap list|actions <class>, keymap classes
# Keys: C-x, Ctrl-x, ctrl+x, ^x, M-x, Alt-x, S-Up, F5, PgDn, Space, "C-w s"
#
# Some default global keys: M-w close tab, M-, / M-. tree / tools panel,
# M-/ zoom, M-\ cycle layout, M-; / M-' next / previous tab, M-0 tab list,
# M-1..9 tab by number, M-S-arrows resize, M-x command line.
# keymap bind global F9 build
# keymap bind global {C-c h} {help keys}
# keymap bind csv x sort
# keymap bind tree n down
# keymap bind tree p up
# keymap bind editor.insert ( {editor insert "()"}
# keymap bind editor.normal Q delete-line
#
# What the status bar shows of the keys (doc/tcl-reference.md, statusbar):
#   statusbar show <command|prefix-id> ?-priority N? ?-label TEXT? ?-short TEXT? ?-solo?
#   statusbar verbosity auto|expanded|compact|abbr   (default: auto)
#   statusbar hide <name>, statusbar list, statusbar clear
#   statusbar paging ?-key KEY? ?-every 2s? | off   (default: -every 2s)
# keymap prefix global C-w -id win -label {~%k~:Win} -priority 8
# statusbar show close-other -solo
# statusbar paging -key C-n
# keymap bind global F9 build -label {~%k~:Build} -short {~%k~:B}
# statusbar show build

# ─── Colors ──────────────────────────────────────────────────────────────────
# App-level colors are an ANSI number (0-255): set color.<role> <number>.
#
# Chrome/framework styles (configurable via "fg bg [attrs]" format):
#   chrome:      status_bar, status_bar_modal, bar, tab_focused, tab_active,
#                scrollbar_track, scrollbar_thumb, status_question, status_highlight
#                (status_question: a y/n question in the status bar;
#                status_highlight: its highlighted words, and tree matches)
#   popup:       background, border, selected
#   interactive: cursor_focused, input_cursor, search_match
#
#   fg/bg: ansi number (0-15), p:N (palette 0-255), rgb:RRGGBB
#   attrs: bold, italic, underline, dim (space-separated)
#
# Example overrides (uncomment to customize):
# set color.chrome.status_bar       "7 p:236"
# set color.chrome.status_bar_modal "15 p:18"
# set color.chrome.bar              "7 0"
# set color.chrome.tab_focused      "14 4 bold"
# set color.chrome.tab_active       "0 rgb:c0c0c0 bold"
# set color.chrome.scrollbar_track  "8"
# set color.chrome.scrollbar_thumb  "0 7"
# set color.popup.background        "15 0"
# set color.popup.border            "6 0"
# set color.popup.selected          "15 4 underline"
# set color.interactive.cursor_focused  "15 4 underline"
# set color.interactive.input_cursor    "0 7"
# set color.interactive.search_match    "15 rgb:444400"
# set color.chrome.status_question  "11 0 bold"
# set color.chrome.status_highlight "15 0 bold"
#
# App-level colors (fg only, ansi number):
#   git:    added, modified, untracked, ignored, conflict
#   diff:   added, deleted, fold
#   editor: gutter, list_chars
#   diag:   error, warning, info, hint
#   tree:   directory
#   todo:   normal, done, important
#   msg:    error, warning, info, debug
#
# set color.git.added 2
# set color.git.modified 12
# set color.git.untracked 1
# set color.git.ignored 8
# set color.git.conflict 5
# set color.diff.added 2
# set color.diff.deleted 1
# set color.diff.fold 8
# set color.editor.gutter 8
# set color.editor.list_chars 8
# set color.diag.error 1
# set color.diag.warning 3
# set color.diag.info 6
# set color.diag.hint 8
# set color.tree.directory 14
# set color.todo.normal 7
# set color.todo.done 8
# set color.todo.important 1
# set color.msg.error 9
# set color.msg.warning 11
# set color.msg.info 7
# set color.msg.debug 8

# ─── LSP ─────────────────────────────────────────────────────────────────────
# set lsp.timeout 10          ;# seconds to wait for LSP response (default: 10)
#
# LSP servers are auto-detected. Override with lsp-server command:
# lsp-server rust rust-analyzer --target-dir /tmp/target
# lsp-server python pyright --stdio
# lsp-server typescript typescript-language-server --stdio
#
# Disable LSP for a language:
# lsp-disable markdown
#
# Set environment variables for LSP servers:
# lsp env rust CARGO_TARGET_DIR "/tmp/kairn-target"
# lsp env rust RUST_BACKTRACE 1
#
# Use lsp-start hook for dynamic configuration:
# hook add lsp-start -filter "rust" {
#     set target [system exec "cargo metadata --format-version=1 2>/dev/null | jq -r .target_directory"]
#     if {$target ne ""} { lsp env rust CARGO_TARGET_DIR $target }
# }

# ─── Hooks ───────────────────────────────────────────────────────────────────
# Hook events (filter = the text a -filter glob is matched against; a path
# filter is a whole path: "*.rs", "*/main.rs"):
#   pre-save           Before a file is saved; its edits are saved (filter = path)
#   file-save          After a file is saved (filter = path)
#   file-open          A file was opened in a tab (filter = path)
#   file-close         A file's tab was closed (filter = path)
#   tab-switched       The focused tab changed (filter = its path, else title)
#   build-done         A build or test ended (filter = ok, failed, stopped)
#   startup            Once, when kairn is up
#   char-inserted      A character was typed (filter = the char)
#   char-deleted       A character was deleted (filter = the char)
#   word-completed     A word was finished (filter = the word)
#   idle               No key for N ms, once per pause (-filter N; default 1000)
#   paste              Text was pasted (filter = the text)
#   mode-changed       The editor mode changed (filter = normal, insert, visual, ...)
#   selection-changed  The selection changed (filter = visual, ...; "" when gone)
#   lsp-start          An LSP server starts (filter = language)
#
# Syntax: hook add <event> ?-filter <pattern>? { body }
#
# Examples:
# hook add file-save -filter "*.rs" { build run }
# hook add file-open -filter "*.rs" { lsp start rust }
# hook add build-done -filter failed { view status "build failed" }
# hook add startup { view status "Welcome!" }
# hook add tab-switched { view status [editor current-file] }
# hook add char-inserted -filter "(" { editor insert ")" }
# hook add char-inserted -filter "{" { editor insert "}" }
# hook add word-completed -filter "todo" { editor replace-word "// TODO(user):" }
# hook add idle -filter 5000 { editor save-all }
# hook add mode-changed -filter insert { view status "-- INSERT --" }

# ─── Key Bindings: scripts ───────────────────────────────────────────────────
# Quote the current selection (C-c then q):
# keymap bind global {C-c q} {
#   set sel [editor get-selection]
#   editor replace-selection "\"$sel\""
# }

# ─── File Operations (Alt-f / ƒ prefix in tree) ──────────────────────────────
# Alt-f (ƒ on macOS) opens file ops prefix in tree panel:
#   n:new  N:dir  d:del  r:rename  c:copy  m:mark  u:unmark  M:Move  C:Copy
# These commands also work from M-x:
#   new-file <path>         ;# create file (and parent dirs)
#   new-dir <path>          ;# create directory
#   delete-file <path>      ;# delete file or directory
#   rename-file <old> <new> ;# rename/move
#   copy-file <src> <dest>  ;# copy file or directory

# ─── View Commands ───────────────────────────────────────────────────────────
#   view theme dark|light|auto|toggle
#   view zoom                    ;# toggle maximize current panel
#   view toggle-tree             ;# show/hide file tree
#   view toggle-tools            ;# show/hide tools panel
#   view layout                  ;# cycle layout mode (auto/wide/tall)
#   view focus left|center|right ;# focus a panel
#   view status "text"           ;# flash text in status bar
#   view message info|warn|error origin "text"

# ─── Build Commands ──────────────────────────────────────────────────────────
#   build run ?<cmd>?            ;# run build (optional custom command)
#   build test ?<cmd>?           ;# run tests
#   build test-file              ;# test current file
#   build test-at-cursor         ;# test function at cursor
#   build next-error             ;# jump to next error
#   build prev-error             ;# jump to previous error

# ─── Git Commands ────────────────────────────────────────────────────────────
#   git stage <file>             ;# stage a file
#   git unstage <file>           ;# unstage a file
#   git untrack <file>           ;# untrack a file
#   git commit <message>         ;# commit with message
#   git blame                    ;# show blame annotations
#   git noblame                  ;# hide blame annotations
#   git log                      ;# show git log
#   git diff                     ;# show diff for current file
#   git base <commit> ?<repo>?   ;# baseline the Git panel (no args: clear all)

# ─── Split Commands ──────────────────────────────────────────────────────────
#   split vsplit ?<file>?        ;# vertical split
#   split hsplit ?<file>?        ;# horizontal split
#   split close                  ;# close split
#   split focus                  ;# cycle focus between panes
#   split open <path>            ;# open file in other pane
#   split linked ?<bool>?        ;# toggle linked scroll
#   split direction              ;# query current split direction

# ─── Editor Commands ─────────────────────────────────────────────────────────
#   editor open <path> ?-line N? ?-col N?
#   editor save / save-all / close
#   editor undo / redo
#   editor goto <line> ?<col>?
#   editor insert <text>
#   editor search <pattern>      ;# highlight matches
#   editor clear-highlight       ;# clear search highlight
#   editor mark <a-z>            ;# set a mark at the cursor
#   editor jump-mark <a-z>       ;# go to a mark
#   editor set <option>          ;# an editor :set option (wrap, nowrap, ...)
#   editor get-selection         ;# returns selected text
#   editor replace-selection <t> ;# replace selection
#   editor get-line ?<n>?        ;# get line text (default: cursor line)
#   editor delete-line ?<n>?     ;# delete line
#   editor replace-word <text>   ;# replace word under cursor
#   editor diff-revert           ;# revert diff hunk at cursor
#   editor current-file / current-line / current-col
#   editor modified? / filetype

# ─── LSP Commands ────────────────────────────────────────────────────────────
#   lsp hover                    ;# show hover info
#   lsp definition               ;# go to definition
#   lsp references               ;# find references
#   lsp rename <new-name>        ;# rename symbol
#   lsp format                   ;# format document
#   lsp start ?<pattern>?        ;# start LSP server matching pattern
#   lsp restart ?<pattern>?      ;# restart LSP server
#   lsp stop ?<pattern>?         ;# stop LSP server
#   lsp status                   ;# show LSP status (via M-x lsp-status)

# ─── Todo Commands ───────────────────────────────────────────────────────────
#   todo add <text> ?-parent <path>?  ;# add item (path = dot-separated indices)
#   todo remove <path>           ;# remove item
#   todo complete <path>         ;# toggle completion
#   todo toggle-important <path> ;# toggle important flag
#   todo edit <path> <text>      ;# rename item
#   todo swap <path> up|down     ;# reorder item
#   todo promote <path>          ;# decrease nesting
#   todo demote <path>           ;# increase nesting
#   todo list                    ;# (reserved, tree panel shows todos)

# ─── Grep ────────────────────────────────────────────────────────────────────
#   grep <pattern>               ;# search every workspace root, open a results tab
#   grep -i -w -F <pattern>      ;# ignore case, whole words, fixed string
#                                ;# (-a, all roots, is accepted: it is the default)

# ─── MCP Tool Permissions ────────────────────────────────────────────────────
# Reading tools run; writing tools ask first (y/n in the status bar).
#   mcp-permission <tool>|*read|*write allow|confirm|deny
# mcp-permission eval_tcl deny
# mcp-permission *write allow

# ─── System Commands ─────────────────────────────────────────────────────────
#   system exec <cmd>            ;# run shell command, return output
#   system env <var>             ;# get environment variable
#   system set-env <var> <val>   ;# set environment variable
#   system root-dir              ;# project root directory
#   system roots                 ;# all workspace roots (newline-separated)
#   system add-root <path>       ;# add workspace root directory
#   system remove-root <path>    ;# remove workspace root
#   system home-dir              ;# user home directory
#   system platform              ;# os name
#   system clipboard-get         ;# read system clipboard
#   system clipboard-set <text>  ;# write to system clipboard

# ─── Window Title ────────────────────────────────────────────────────────────
# Tcl expression evaluated periodically. Result becomes the terminal window title.
# OSC 2 is emitted only when the result changes.
#
# Available commands for use in the expression:
#   system user              — current username
#   system hostname          — full hostname
#   system hostname 1        — first component of hostname (before first '.')
#   system short-pwd 20      — project root, ~ for home, smart-truncated to 20 chars
#   system busy              — returns "*" if kiro sessions are active, "" otherwise
#
set window.title-expr {kairn:[system user]@[system hostname 1]:[system short-pwd 20][system busy]}

# ─── Project Root Override ───────────────────────────────────────────────────
# Define a `project-root` proc to override automatic root detection.
# Called with the file path when opening a file via CLI.
# Return a directory path, or empty string to fall back to built-in detection.
#
# Example: super-project with multiple git repos under one workspace:
# proc project-root {path} {
#     # Always use ~/workspace/myproject as root
#     if {[string match "*/myproject/*" $path]} {
#         return "/home/user/workspace/myproject"
#     }
#     return ""
# }

# ─── Navigation ──────────────────────────────────────────────────────────────
# Ctrl+P           Fuzzy file finder (type path fragments, Enter opens)
# /                Incremental search (cursor jumps to match as you type)
#                  Backspace returns cursor toward start, Esc cancels
#
# Incremental search is on by default; it is an editor option, not a
# setting: `:set noincsearch` / `:set incsearch` in an editor.
#
# Scrolloff — keep cursor N lines from viewport edge (default: 3):
# set editor.scrolloff 5
#
# ─── CSV/Table View ──────────────────────────────────────────────────────────
# Left/Right arrows  Horizontal scroll (columns)
# :text              Switch back to text editor
# :tab               Open current file as CSV table

# ─── Clipboard ───────────────────────────────────────────────────────────────
# :clipboard       Open clipboard viewer (tool panel, shows ring entries)
# Ctrl+C           Copy selection (in any InputLine or editor visual mode)
# Ctrl+V / Ctrl+Y  Paste from clipboard ring
# "ayy             Yank to named register 'a'
# "ap              Paste from named register 'a'
#
# Tcl: system clipboard-get / system clipboard-set <text>
# MCP: clipboard_copy, clipboard_paste, clipboard_list
#
# set clipboard.max_entries 100   ;# default: 50
