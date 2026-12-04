# Terminal scroll mode (C-S-Up)

Requested 2025-12-02.

## Status

Implemented: txv 556bb10 (PtyTerminal scroll mode, PageKeys) and kairn
(keys.scroll, terminal.pageup, tab badge, status `SCROLL n/m`, M-x scroll
and peek, keys.peek, ^O no longer a default key). The nerd glyph set uses
`⇅` too (the plain arrow is in every Nerd Font). Tests:
`txv-widgets/src/pty_scroll_mode_tests.rs` (12),
`tests/terminal_scroll_mode.rs` (8, real shell process),
`src/config_terminal_tests.rs` (4).

## Why

On another host the kiro tab did not scroll back. That was older kairn
code (fixed by 77236bf and 21ef332, Nov 26 and 28), but it showed that
PgUp/PgDn are always taken by kairn: a program in the terminal (kiro,
less, vim) never sees them. Shift-PgUp is not an option because xterm,
iTerm and other terminals take it for their own scrollback.

## Design

- `C-S-Up` (setting `keys.scroll`) turns scroll mode on and off in the
  focused terminal tab. It used to open the tab dropdown, which `C-S-Down`
  and `M-0` still do.
- In scroll mode: Up/Down scroll one line, PgUp/PgDn a page, Home goes to
  the oldest line kept, End to the newest. Esc or `C-S-Up` leaves and
  shows the live screen again.
- The view is the existing one:
  - `terminal.cursor-area` > 0 (default 3): split view, history on top,
    the separator with the gap, the live last lines below. Typing (any
    other key) goes to the program and scroll mode stays, so you can read
    an earlier answer while writing the next prompt.
  - `terminal.cursor-area` 0, or a pane too small for the split: the
    whole pane shows history. Typing leaves scroll mode, jumps to the
    cursor, and the key goes to the program.
  - The history does not move while new output arrives.
- Outside scroll mode PgUp/PgDn go to the program. Setting
  `terminal.pageup scroll|app` (default `app`); `scroll` keeps the old
  behavior (PgUp opens the scrolled view, any other key closes it).
- Indicators:
  - the tab gets a scroll badge in place of the activity badge:
    `⇅` (nerd and utf), `^v` (ascii);
  - a dot is added when new output arrived since scroll mode started:
    `⇅•`, `^v*`; the badge stays on unfocused tabs;
  - the status bar mode shows `SCROLL n/m`: n lines back of m kept.
- `C-S-Up` outside a terminal tab says so in the status bar.

## Also

- `^O` (peek at the screen under kairn) is no longer a default key: kiro
  uses it. It is the M-x command `peek`; `set keys.peek "Ctrl-o"` brings
  the key back.
- Found on the way: the documented Tcl `keymap bind` / `keymap unbind` do
  nothing (they were silently ignored). They now warn in the status bar;
  implementing them is a separate task.
- Not done here: alt-screen support in the terminal emulator (vim, less
  and htop write over the main screen and fill the scrollback). Separate
  task. Making every workspace key configurable is also separate.

## Tests

txv unit tests (PtyTerminal without a PTY, fed with text):
- toggle on/off; Up/Down by line, PgUp/PgDn by page, Home/End; Esc.
- split view: typing keeps scroll mode; freeze: typing leaves it.
- history holds still while output arrives, in both views, also with a
  full scrollback ring.
- new-output flag set by output in scroll mode, cleared on leaving.
- PgUp/PgDn go to the program in `app` mode, scroll in `scroll` mode.
- position (lines back, lines kept).

kairn behavioral tests (real shell tab, hundreds of output lines):
- C-S-Up in a terminal tab shows the badge and `SCROLL`; again removes it.
- PgUp in scroll mode shows earlier lines; typing a command in split view
  runs it and the history stays; with cursor-area 0 typing returns live.
- PgUp outside scroll mode reaches the program (`terminal.pageup app`).
- the dot appears when output arrives while scrolled.
- C-S-Up in an editor tab: status message, nothing else.
- `keys.scroll` rebinds it; ^O does nothing by default; M-x peek exists.
