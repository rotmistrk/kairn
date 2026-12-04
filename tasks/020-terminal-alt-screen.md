# Terminal alt screen

Requested 2025-12-04. Status: implemented (txv ba337f1; kairn
`TermSettings::shell/kiro/run`). Tests: `txv-render/src/termbuf/alt_screen_tests.rs`
(7), `tests/terminal_alt_screen.rs` (4, real shell), config tests.
Run tabs now get the terminal settings too (cursor area, PgUp/PgDn), which
they did not before.

Full-screen programs (vim, less, htop, `git log` in a pager) switch the
terminal to its alternate screen (`ESC [ ? 1049 h`, also `?47` / `?1047`)
and back when they exit. kairn's terminal emulator ignores this today, so
those programs draw over the shell's screen and their screens end up in
the scrollback.

## Design

- txv `TermBuf`: a second grid for the alt screen, with no scrollback.
  `?1049 h` saves the cursor and switches (cleared); `?1049 l` switches
  back and restores the cursor; `?47`/`?1047` the same without the cursor.
  Resize applies to both grids.
- While the alt screen is on, PgUp/PgDn always go to the program; scroll
  mode shows the history, which holds only the main screen's lines.
- Settings, each `on|off`, default on:
  - `terminal.alt-screen` for shell tabs,
  - `kiro.alt-screen` for kiro tabs,
  - `run.alt-screen` for "run in terminal" tabs (`:!`, M-x run, builds
    shown in a terminal).
  Off: the escape is ignored, as today.

## Tests

- txv: switch in and out (content, cursor, no scrollback while on), resize
  while on, nested/duplicate switches, `?47` and `?1047`.
- kairn: a real shell tab running a script that enters the alt screen,
  draws, and leaves: the shell screen comes back untouched and the
  scrollback holds no alt-screen lines; with the setting off, today's
  behavior; each of the three settings applies to its own kind of tab.
