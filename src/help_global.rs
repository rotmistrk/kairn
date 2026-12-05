//! Help text: global, tree, terminal, git, todo, commands, and scripting.

use crate::help_global_extra;
use crate::help_topic_keys::help_entries;
use crate::help_topic_views::help_csv_body;
use crate::keymap::default_bindings;

/// Generate help text for global keys, panels, commands, and scripting.
pub fn help_global() -> String {
    let mut s = String::new();
    s.push_str(&help_navigation());
    s.push_str(&help_panels());
    s.push_str(&help_views());
    s.push_str(&help_commands());
    s.push_str(&help_global_extra::help_scripting());
    s.push_str(help_global_extra::help_hooks());
    s.push_str(help_global_extra::help_scope());
    s
}

fn help_navigation() -> String {
    let mut s = String::new();
    s.push_str(help_focus_tabs());
    s.push_str(help_resize_splits());
    s
}

fn help_focus_tabs() -> &'static str {
    "\
─── Slot Focus ─────────────────────────────────
  F2              Focus tree (left slot)
  F3              Focus main (center slot)
  F4              Focus terminal (right slot)
  F5              Zoom toggle (maximize focused slot)
  F6              Messages window
  Ctrl-Shift-Left   Focus previous panel (ring)
  Ctrl-Shift-Right  Focus next panel (ring)

─── Tabs ───────────────────────────────────
  Ctrl-Shift-Down     Open tab dropdown picker
  Alt-0               Tab dropdown (list all tabs)
  Alt-1..9            Select tab by number
  Alt-;               Next tab
  Alt-'               Previous tab
  Alt-w               Close active tab

"
}

fn help_resize_splits() -> &'static str {
    "\
─── Panel Resize ────────────────────────────────
  Alt-Shift-Left    Move border left
  Alt-Shift-Right   Move border right
  Alt-Shift-Up      Move border up
  Alt-Shift-Down    Move border down
  ≠ (Alt+=)         Grow subpanel
  – (Alt+-)         Shrink subpanel

─── Splits & Layout ───────────────────────────────
  Ctrl-W …        Subpanel prefix:
    s               Split horizontal
    v               Split vertical
    c               Close this subpanel
    o               Close other (:only)
    w / Ctrl-W      Cycle focus
    m               Move tab to other
    + / -           Grow / shrink
    =               Equalize
  Alt-=             Grow subpanel
  Alt--             Shrink subpanel
  Alt-,             Toggle tree panel
  Alt-.             Toggle tools panel
  Alt-/             Zoom toggle
  Alt-\\             Cycle layout mode
"
}

fn help_panels() -> String {
    let mut s = String::new();
    s.push_str(help_global_tree_git());
    s.push_str(help_todo_terminal());
    s
}

fn help_global_tree_git() -> &'static str {
    "\
─── Global ────────────────────────────────
  F1              Show this help
  Ctrl-Q          Quit
  Ctrl-Z          Suspend to shell
  Ctrl-D          Diff current file vs HEAD
  Ctrl-L          Repaint screen
  M-x (Alt-x/≈)  Command mode prompt

─── File Tree (left slot, \"Files\" tab) ────────────────
  j / Down        Move cursor down
  k / Up          Move cursor up
  Enter / Right   Open file / expand directory
  h / Left        Collapse directory
  Ctrl-.          Toggle hidden (dot) files
  /               Filter (fuzzy search)
  Icons: set tree.icons true (requires Nerd Font)

─── Git Panel (left slot, \"Git\" tab) ─────────────────
  j / Down        Move cursor down
  k / Up          Move cursor up
  Enter           Open file (keep focus in tree)
  Right           Open file (focus editor)
  s               Stage file
  u               Unstage file
  x               Untrack file
  c               Commit (opens message prompt)

"
}

fn help_todo_terminal() -> &'static str {
    "\
─── Todo Panel (left slot, \"Todo\" tab) ────────────────
  j / Down        Move cursor down
  k / Up          Move cursor up
  Enter / Right   Expand / collapse
  Space           Toggle completed
  !               Toggle important
  e               Edit title (inline)
  n               New sibling task
  b               New child (subtask)
  d               Delete task
  J / K           Swap down / up
  H / L           Promote / demote (change nesting)

─── Terminal (right slot) ────────────────────────────
  Ctrl-Shift-Up  Scroll mode on/off (keys.scroll; tab badge ⇅, • = new output)
    Up/Down a line, PgUp/PgDn a page, Home/End oldest/newest, Esc leaves
    Split view (terminal.cursor-area > 0): typing goes to the program
    Full view (cursor-area 0): typing leaves scroll mode
  PgUp / PgDn    Go to the program (terminal.pageup scroll: scroll back);
                 always to a full-screen program (vim, less)
  Full-screen programs get their own screen: terminal.alt-screen,
    kiro.alt-screen, run.alt-screen (on by default)
  (all other keys pass through to the shell/kiro)
  M-x peek       Show the terminal under kairn (keys.peek; no default key)
"
}

fn help_views() -> String {
    let mut s = String::new();
    s.push_str(&help_csv_body(&help_entries(&default_bindings())));
    s.push_str(help_structured_view());
    s
}

fn help_structured_view() -> &'static str {
    "\
─── Structured View (JSON/JSONC/JSONL) ──────────────────
  j/k ↓/↑  Navigate | g/G  First/last | Tab  Key↔Value
  Space/l/→  Expand | h/←  Collapse/parent | Enter  Edit
  n  New sibling | b  New child | d  Delete | c  Clone
  y  Yank JSON | p  Paste after | t  Cycle type | T  Dict↔Array
  J/K  Swap down/up | H/L  Promote/demote | !  Inline toggle
  s  Sort | S  Sort by path | f  Filter | F  Clear filter
  u  Undo | Ctrl-R  Redo | :  Command mode | :w  Save

"
}

fn help_commands() -> String {
    let mut s = String::new();
    s.push_str(help_commands_core());
    s.push_str(help_commands_extra());
    s
}

fn help_commands_core() -> &'static str {
    "\
─── Command Mode (M-x) ──────────────────────────────
  help            Show help
  quit            Quit
  edit <path>     Open file in editor (creates if new)
  e <path>        Short for edit
  save            Save current file
  undo / u        Undo in the focused editor, table or tree
  redo / red      Redo in the focused editor, table or tree
  close           Close current tab
  tab-rename <n>  Rename tool tab
  shell           New shell tab
  kiro [--agent=name]  New kiro session
  struct          Switch to structured view (JSON/CSV/TSV)
  text            Switch to plain text editor
  tab             Open current file as CSV/TSV table
  build           Run build command in the Build tab; Ctrl-C there stops
                  it, closing the tab or building again stops the old run
  run             Run project
  test            Run tests
  test-file       Test current file
  test-at-cursor  Test at cursor
  next-error      Jump to next diagnostic/error
  prev-error      Jump to previous diagnostic/error
  lsp-rename <n>  Rename symbol (LSP)
  lsp-status      Show LSP server status
  code-action     Show code actions (LSP)
  paste           Paste from system clipboard
  messages        Show messages window
  grep <pattern>  Search all workspace roots (-i -w -F); results stream in,
                  tab badge shows time and matches/lines; Ctrl-C stops,
                  closing the tab cancels
  replace /p/r/   Find & replace across all roots: Enter applies one,
                  A applies all, Ctrl-C stops the search
  add-root <path> Add workspace root directory
  remove-root <p> Remove workspace root

"
}

fn help_commands_extra() -> &'static str {
    "\
  diff            Diff current file
  blame           Show git blame annotations
  noblame         Hide git blame
  log [-r repo] [branch|--all|%]
                  Git log of every workspace repository (or one, or the
                  active file's history). In the Log tab: r cycles the
                  repository, m loads 400 more, b/B set/clear this
                  repository's baseline, t/T baseline every repository
                  as of the selected commit's time / clear all
  git-base [repo] <commit>
                  Baseline for the Git panel (no argument: clear all)
  split [<file>]  Horizontal split
  vsplit [<file>] Vertical split
  zoom            Zoom toggle (maximize panel)
  layout          Cycle layout mode (auto/wide/tall)
  move-tab        Move tab to other subpanel
  cycle-subpanel  Cycle focus between subpanels
  grow-subpanel   Grow current subpanel
  shrink-subpanel Shrink current subpanel
  toggle-tree     Show/hide tree panel
  toggle-tools    Show/hide tools panel
  grow / shrink   Move panel border right/left
  grow-v / shrink-v  Move panel border down/up
  focus-left/right/up/down  Move focus between panels (ring)
  tab-next / tab-prev  Switch tabs in current panel
  theme <mode>    dark / light / auto / toggle
  git-stage <p>   Stage file
  git-unstage <p> Unstage file
  git-untrack <p> Untrack file
  git-commit <m>  Commit with message
  Tab             Complete command / file path

  Anything not recognized is evaluated as Tcl script.
"
}
