//! Help text: editor keybindings (normal, insert, visual, search, ex).

/// Generate help text for editor modes.
pub fn help_editor() -> String {
    let mut s = String::new();
    s.push_str(help_normal_mode());
    s.push_str(&help_visual_search_ex());
    s.push_str(help_diff_insert());
    s
}

fn help_normal_mode() -> &'static str {
    "\
─── Editor — Normal Mode ─────────────────────────────
  h/j/k/l         Move left/down/up/right
  w / b / e       Word forward / backward / end
  0 / $ / ^       Line start / end / first non-blank
  gg / G          File start / end
  <N>G / <N>gg    Go to line N
  Ctrl-D/U        Half page down / up
  Ctrl-F/B        Full page down / up
  %               Match bracket
  f/F/t/T <ch>    Find char forward/back, till char
  ; / ,           Repeat / reverse last find

  i / a           Insert before / after cursor
  I / A           Insert at line start / end
  o / O           Open line below / above
  x / X           Delete char forward / backward
  s / S           Substitute char / line
  C               Change to end of line
  D               Delete to end of line
  dd / dw / d$    Delete line / word / to end
  db / d0 / d^    Delete word back / to start / non-blank
  cc / cw / c$    Change line / word / to end
  yy / yw / y$    Yank line / word / to end
  p / P           Paste after / before
  u / Ctrl-R      Undo / redo
  . (dot)         Repeat last edit
  r <ch>          Replace char under cursor
  J               Join lines
  ~               Toggle case
  >> / <<         Indent / unindent
  m<a-z>          Set mark | '<a-z>  Jump to mark
  v / V           Visual / visual-line mode

─── Editor — LSP (Normal Mode) ───────────────────────
  gd              Go to definition
  gr              Find references
  gR              Rename symbol (prompts for name)
  K               Hover info
"
}

fn help_visual_search_ex() -> String {
    let mut s = String::from(
        "\
─── Editor — Visual Mode ─────────────────────────────
  h/j/k/l/w/b/e  Extend selection
  0 / $ / ^      Start / end / first non-blank
  G / gg          File end / start
  d / x           Delete selection
  c               Change selection
  y               Yank selection
  > / <           Indent / unindent selection
  :               Ex command on selection
  Esc             Exit visual mode

─── Editor — Search ──────────────────────────────
  /pattern        Search forward
  n / N           Next / previous match
  * / #           Search word under cursor fwd / back

",
    );
    s.push_str(help_ex_commands());
    s.push_str(help_markdown_tables());
    s
}

fn help_ex_commands() -> &'static str {
    "\
─── Editor — Ex Commands (:) ─────────────────────────
  :w              Save
  :w FILE         Write the buffer to FILE (the tab keeps its file); :w! FILE replaces
  :wq FILE        Write to FILE, then close
  :q              Close (prompts if unsaved)
  :q!             Force close (discard changes)
  :wq / :x        Save and close
  :<N>            Go to line N
  :%s/pat/rep/g   Substitute (% = all lines)
  :d              Delete line(s)
  :y              Yank line(s)
  :set wrap/nowrap/number/nonumber/list/nolist
  :set rainbow/norainbow/guides/noguides
  :set gutter-signs/nogutter-signs
  :e <path>       Open file
  :diff            Diff vs HEAD (unified, 3 context lines)
  :diff -U5        Diff with 5 context lines
  :diff -w         Diff ignoring whitespace
  :diff -y         Side-by-side diff (split view)
  :diff --base <r> Diff vs branch/commit/remote
  :nodiff          Exit diff mode
  :blame           Show git blame annotations
  :noblame         Hide git blame
  :split <file>    Horizontal split
  :vsplit <file>   Vertical split
  :only            Close split
  :revert          Revert hunk under cursor (in diff mode)
  :fmt             Format file via LSP (Markdown: align the table at the cursor)
  :fmt all         Markdown: align every pipe table in the file
  V:fmt            Format selected range via LSP (Markdown: tables in the selection)
  :fmt!            Format file using built-in formatter (JSON/JSONC)
  :fmt! --indent 4 --sort-keys
"
}

fn help_diff_insert() -> &'static str {
    "\
─── Editor — Diff Mode ─────────────────────────────
  j / k           Move down / up
  n / N           Next / previous hunk
  g / G           Jump to start / end
  R               Revert hunk under cursor
  Enter           Exit diff, jump to line
  Esc             Exit diff mode
  /               Search
  :revert / :rev  Revert hunk (ex command)

─── Editor — Side-by-Side Diff (:diff -y) ────────────
  j / k           Scroll down / up
  g / G           Jump to start / end
  Space / PgDn    Page down
  PgUp            Page up
  /               Search
  :               Command mode
  q / Esc         Exit side-by-side diff

─── Editor — Insert Mode ─────────────────────────────
  Esc             Return to normal mode
  Arrow keys      Move cursor
  Backspace       Delete backward
  Delete          Delete forward
  Tab             Insert tab character
  Ctrl-N / Ctrl-P Next / previous completion item

─── Editor — Completion Popup ────────────────────────
  Down / Up       Select next / previous item
  Enter / Tab     Accept completion
  Esc             Dismiss popup
"
}

fn help_markdown_tables() -> &'static str {
    "\
─── Editor — Markdown Tables ─────────────────────────
  :md-tables [raw|rendered]  Show this tab's Markdown tables as text or drawn
  :md-sort [N] [asc|desc]    Sort the table's rows by column N (default: the cursor's)
  Markdown tables (drawn):  Tab / Shift-Tab  next / previous cell (aligns the table)
    Enter next row, same column (after the last row: a plain line; a | first in it makes it a row)
    Tab in the last cell adds a row   Alt-Enter  <br> in the cell
    |  split the cell (new column)   Ctrl-V |  or  \\|  a pipe in the text
    Backspace at cell start / Delete at cell end: twice merges the columns
    o / O  add a row   A / I  cell end / start   D / C  to the end of the cell
    h l  across cells   j k  by screen row   0 $  row ends   Home End  cell ends
    w b e  words, across cells   v  select inside a cell   V  select rows
    Ctrl-V  select columns (h l extend): d delete, y yank, p / P paste right / left
"
}
