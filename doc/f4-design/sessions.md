# Sessions: state outside the project, a session manager, remote hosts (parked draft)

Combines three notes: `state.dir` (scan limits), "Separate effort: kairn
session management and headless server", and "Some more ideas". Open
points are marked **Q**. Parked: the live-session part (switching, the
split) needs more thought; Phase 1 can go ahead under the constraints
below without deciding it.

## Today

| What | Where | Notes |
|---|---|---|
| Session (tabs, splits, Kiro/Claude tabs) | `<root>/.kairn.state` | `session/mod.rs` |
| Todo tree | `<root>/.kairn.todo` | git-ignored (`.kairn.*`), per user |
| Log | `./.kairn.log` (cwd, `-l`) | |
| Project config | `<root>/.kairn/init.tcl`, `.kairn/plugins/` | committed; stays in the project |
| User config | `$XDG_CONFIG_HOME/kairn/init.tcl`, `~/.kairn/config.tcl`, `~/.kairn/plugins/` | |
| MCP socket, MCP log, Claude launch files | `$XDG_RUNTIME_DIR/kairn-<hash>.sock`, … | the name says nothing about the instance |

## Terms

- **Location**: the directory a session belongs to, the root kairn opens
  (`kairn DIR`, default `.`; for `kairn FILE`, the project root detected
  from the file). One location, one session.
- **Session state**: what kairn writes and nobody edits by hand: the
  layout and tabs (`.kairn.state`), the todo tree (`.kairn.todo`, edited
  only through kairn), the log, the running instance's pid and socket.
- **Session files**: what a person edits or copies with the project:
  `.kairn/init.tcl`, plugins. They stay in the location, always.
- **The one thing written into a location with central state**: what an
  agent needs to find kairn there: the patched Kiro agent
  (`.kiro/agents/`, `mcp/agent_patch.rs`) and its steering
  (`.kiro/steering/`); Claude Code's launch files already live in
  `$XDG_RUNTIME_DIR`. Nothing else: no index, no marker.
- **State root**: a directory that holds the state of many sessions, one
  subdirectory per location. Default `$XDG_STATE_HOME/kairn`
  (`~/.local/state/kairn`); `set state.root DIR` in the user config or
  `--state-root DIR` changes it.

So there are two places a session's state can be:

```
local:    <location>/.kairn.state             (today)
central:  <state root>/sessions/<slug>-<hash8>/
            session.json   location, host, created, last opened
            state          the layout and tabs
            todo           the todo tree
            log
```

Live instances (pid, MCP socket, start time) are not recorded here but in
`$XDG_RUNTIME_DIR` next to the socket: per machine, emptied on reboot, so
no stale entries pile up, and a state root on a shared home never shows
another host's pid. That is live session management, not Phase 1.

`slug` is the location's last path component, `hash8` is from its full
canonical path; `session.json` holds the full path, so nothing is decoded
from the name.

## Where the state is: one rule

Inputs: whether local state exists, whether central state exists (under
the state root in effect), and `--state=local|central` on the command line.

| Local state | Central state | `--state` | Uses | Does |
|---|---|---|---|---|
| yes | – | none | local | |
| yes | – | `central` | central | moves local → central, says so |
| – | yes | none | central | |
| – | yes | `local` | local | moves central → local, says so |
| – | – | none | `state.new` (default `local`) | creates it there |
| – | – | `local`/`central` | that one | creates it there |
| yes | yes | any | as `--state` says, else local | warns: two copies; the other is left alone |

There is only ever one copy after a move. "Central" always means the state
root in effect (default or `--state-root`), so `--state=central` works
without configuration. `state.new` and `state.root` come from the user
config only, never from a project's `.kairn/init.tcl`.

This covers the three situations:

1. Home-based state root, a state per location: `set state.new central`.
2. A state root named on the command line: `--state-root DIR` (with
   `--state=central` to move an existing session there).
3. State in the run directory: the default, today's behaviour.

Local state stays local and is not indexed: the manager lists the
sessions under a state root, and the one in the current directory.

## The manager: `kairn -m`

- `kairn -m` lists the sessions under the state root (and the one in the
  current directory): name, location, last opened, running or not; for
  running ones, the tabs and agent states over MCP. Enter opens one; `d`
  forgets one (asks first).
- `kairn -m DIR` uses another state root.
- In `kairn -m`, Enter replaces the manager with that session (save,
  exec).
- Inside a running kairn the same list is a tool window (`:sessions`).
  To make it visible without a permanent tab (**Q8**):
  - a status bar item for the other sessions: how many run, and how many
    have an agent waiting (also an answer to "status and load");
  - the Welcome screen lists recent sessions.

## Opening a session from inside kairn

kairn does not own the terminal it runs in, but it can tell where it
runs and use that. First that applies:

1. Inside tmux (`$TMUX`): `tmux new-window kairn LOCATION`.
2. iTerm2 (kairn already talks to it): a new tab.
3. Kitty or WezTerm with remote control on: a new tab or window.
4. Otherwise: a kairn terminal tab running `kairn LOCATION`.

`set sessions.open {tmux iterm kitty wezterm tab}` sets the order or
leaves some out. **Q9**: is a kairn tab running a nested kairn the right
last resort, or should it be "replace this kairn" instead?

## Remote hosts

kairn runs `ssh` (decided: no pure-Rust client; the user's `~/.ssh/config`,
agent and jump hosts work, and a replacement such as `wssh` can be set):
`set ssh.cmd {ssh}`. This is the one external command kairn depends on,
and only for remote sessions.

- **Step A**: the manager lists a host's sessions (`ssh host kairn -m
  --json`) and opens one with `ssh -t host kairn LOCATION`, by the rule
  above (tmux window, tab, …).
- **Step B**: a headless kairn owns the PTYs and buffers, the TUI attaches
  locally or over ssh, gets a snapshot then updates, and detaching keeps
  everything running (the tmux replacement). Its own design, later.

## Switching sessions: the TUI apart from the session

Several sessions are known; some have a kairn running, some do not.
Switching to one that does not run can:

1. **Replace** this kairn: save, exec into the other. The current
   session goes down: shells and their scrollback are lost, Kiro and
   Claude tabs come back by session id but an agent in mid-task stops.
2. **Open beside** it in another tmux window or terminal tab (above).
   Both stay up, but only where an outer multiplexer or terminal API
   exists.
3. **Detach and attach**: the current session keeps running without a
   screen, the screen shows the other one. This needs the TUI and the
   session in separate processes.

Only (3) keeps everything running everywhere, and it is the same
machinery as the headless server and remote attach. TXV already has the
seam: the event loop talks to a `Backend` (`txv-core/src/run/mod.rs`:
`poll_event`, `size`, `flush(buffer)`, `set_cursor`), and `txv-render`
already sends only changed cells. So the split can be:

- **Session server**: today's kairn with a socket backend instead of the
  terminal: it owns the views, buffers, PTYs, LSP, MCP socket and scans,
  renders into its buffer and sends cell changes to whoever is attached.
- **Client**: a thin TUI: raw terminal in, keys and resizes to the
  server, cell changes to the screen. It can detach and attach to another
  server; `kairn -m` and the status bar item are its picker.
- **Remote**: the client runs `ssh -t host kairn --attach LOCATION` and
  speaks the same protocol over ssh's stdio: Step A and Step B become one.
- **Value**: agents keep working while you look at another session.

What has to move to the client or be forwarded, because only the client
sees the real terminal: the clipboard (OSC 52), iTerm2 integration,
`:peek` (the terminal under kairn), Ctrl-Z, cursor shape, colour and
glyph detection, the window title.

Questions this raises:

- **Q10**: lifecycle. `:q` ends the session or detaches? A server with no
  client: runs until told to stop (tmux) or exits after a while?
- **Q11**: two clients on one session: both see it at the smaller size
  (tmux), or the latest takes it over?
- **Q12**: keep a one-process mode (`--no-server`: today's kairn) for
  tests, simple use and environments where a server cannot run? Suggested
  yes; the server is the same code with another backend.
- Until the split exists, switching is (1) or (2).

## Open questions

- **Q8**: the status bar item and the Welcome list as the way to the
  sessions; with the split, the item lists servers you can attach to.
- **Q9**: last resort for opening a session from inside kairn.
- Hosts in `-m`: a list in the user config (`set sessions.hosts {a b}`)
  or `~/.ssh/config` hosts?

## Phase 1 constraints (so it decides nothing about live sessions)

1. **The directory name means nothing.** Code finds a session by the
   location in `session.json`, never by computing the name. Sessions per
   host, or several per location, can come later without a migration.
2. **No live-instance registry in Phase 1.** It belongs with live
   sessions, in `$XDG_RUNTIME_DIR` (above).
3. **One writer per state, enforced by a lock.** A move must not race a
   kairn already running on that location, which would write the old copy
   back. Phase 1 needs the lock anyway, and it is the rule a session
   server keeps later (the server holds it; clients never touch state).
4. **One resolver for every state path.** `.kairn.todo` is opened by path
   in the todo panel, the MCP todo tools, the drain handler and the
   session code; all of them ask one "where is this session's X". A
   server/client split needs the same.

Decided already and only kept: one session per location (the MCP socket
name is a hash of the root). Two live sessions on one location would be a
later change to the identity, made small by (1). The state format is
versioned (`session/schema.rs`), so per-client view state (focus, size)
can be split out later as an addition. Flag names are user-facing; pick
them with care, but they can change.

## Phases

1. The state rule: local/central, `state.root`, `state.new`, `--state`,
   `--state-root`, moves under the lock, `session.json`, one path
   resolver; the todo tree and the log go with the state.
2. `kairn -m` and `:sessions`; live instances in `$XDG_RUNTIME_DIR`; the
   status bar item; Welcome list; switching by replace or open-beside.
3. The split: socket backend, thin client, attach/detach (Q10-Q12).
4. Remote attach over `ssh`.
