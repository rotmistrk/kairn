# Kiro session persistence (R2)

Goal: Kiro tabs survive exit, kill and reboot. Each tab reopens its own
conversation. A tab has a stable id; its label is the part of the title after
`Kiro:`.

## Verified facts (kiro-cli 3.10.2, V3)

- A hook gets `session_id`, `hook_event_name`, `cwd` as JSON on stdin; the
  environment of the Kiro process reaches the hook (`KAIRN_TAB`).
- Hooks do not fire when a tab is merely opened. `UserPromptSubmit` fires on
  every prompt (new and resumed sessions) and carries the session id.
- `kiro-cli chat --resume-id <id>` restores the conversation; an unknown id
  prints `Session '<id>' not found`.
- Hooks work in the agent JSON `hooks` array. Kiro rewrites every agent file
  in `.kiro/agents/` on startup (`.bak`, `kiroUpgrade`), converts the 2.x
  camelCase object form to the array form and drops PascalCase object keys.

## Pieces

### Tabs by name (`KiroTabRegistry`)

A map from name to entry. The name is the part of the title after `Kiro:`; it
is the user's reference to a conversation.

```json
"kiro_tabs": {
  "review": {"state": "open",   "session_id": "sess_…", "agent": "kairn", "tab_id": "t…", "order": 0, "last_used": 1797307824},
  "audit":  {"state": "closed", "session_id": "sess_…", "agent": "kairn-reviewer", "last_used": 1797200000}
}
```

- Open entries have a tab; `order` keeps the tab order (a map has none).
- Closing a tab with a session keeps it as `closed` (the history); without a
  session there is nothing to reopen and the entry goes. At most
  `kiro.history` (default 50) closed entries are kept, oldest (`last_used`)
  dropped first. Open entries are never dropped.
- `tab_id` is generated once and never changes; the child gets it as
  `KAIRN_TAB`, so a hook report finds its tab after renames.
- `agent` is the `--agent=` the tab runs (`kairn-<name>` for patched agents).

Old files: `kiro_tabs` missing but the old `kiro_sessions` list present ->
each element becomes an open entry (name = title without `Kiro:`, list
position = order; missing `tab_id`/`agent` get defaults). Only `kiro_tabs` is
written. Entries with missing fields load (state defaults to open); names that
are not valid any more are cleaned up, unusable ones dropped with a warning.

### Names

Letters, digits, `.`, `_`, `-`, at most 40: they never need quoting (M-x
arguments, Tcl, JSON, the hook's shell command, titles). Anything else is
replaced (`my review!` -> `my-review`) and the result is shown; nothing usable
left is an error. Unnamed tabs take the smallest number no open **or closed**
entry uses, so plain `M-x kiro` never lands on a saved conversation. Shell tabs
take the smallest number no open shell tab uses.

### Launch (`M-x kiro`)

kairn consumes `--name NAME` / `--name=NAME` and `--new`; the rest goes to Kiro.

| `NAME` is | without `--new` | with `--new` |
|---|---|---|
| open | focus that tab | error: close it first |
| closed with a session | reopen with `--resume-id`, its own agent | fresh tab, entry replaced |
| unknown, or closed without a session | fresh tab | fresh tab |

An explicit `--agent=` or `--resume-id` in the arguments wins (the explicit
session id is recorded for the tab).

### Rename (`tab-rename`)

A Kiro tab's new name is cleaned up like `--name`. A name an open tab has is
refused; a closed entry of that name is replaced, with a message.

### Eviction (`kiro.evict`)

A full tools panel (`tabs.max`, default 10) closes its least recently used tab;
a running terminal asks first. `kiro.evict close` closes a running Kiro tab
without asking, since it can be reopened by name (`ask` is the default).

### Context with each prompt (`kiro.context`, off by default)

On `UserPromptSubmit` kairn answers the hook with one line about the active
editor of the center panel: `[kairn] The user has src/main.rs open (line 12,
col 4; lines 10-14 selected); git branch main.` (relative to the root, at most
600 characters). `kairn --report-event` prints it; Kiro adds a hook's output
to the prompt. Off, or no editor active, or another event: it prints nothing.

### Status in the title

The tab title stays `Kiro:NAME` (the registry looks tabs up by it). The state
follows in the badge as a word: `Kiro:review ◐ working`, `⏸ waiting`, `◆ done`,
`○ idle`, `✗ error` (`kiro.tab-status word`, default; `glyph` for the badge
alone). Other terminal tabs keep the glyph only.

### Completion

`kiro --name=` completes closed names only (the tab dropdown has the open
ones), fuzzy, newest first, shown with agent and age. `--agent=` completes
agents, fuzzy. Only the last word of the line is completed.

`kiro --resume-id=` completes Kiro's own sessions of the project (the list
read in the background at startup, read again when a hook reports a session
it does not have): fuzzy over title and id, newest first, at most 30, shown
as `title  id…  time  [Kiro:NAME]` or `[NAME, closed]` for a session a tab
has. This is the session picker: any session, including ones kairn never saw,
can be opened in a tab. `kiro --resume-id=X` without `--name` uses the name of
the tab that has X (focus if open, reopen if closed). Empty sessions are
Kiro's to clean (`/sessions clean`).

### Capture (`kairn --report-event`)

Run by Kiro's `UserPromptSubmit` hook. Reads the hook JSON from stdin and
`KAIRN_TAB`, `KAIRN_MCP_SOCKET` from the environment, sends one JSON-RPC
request `kairn/agent_event` `{tab, session_id, event}` to the MCP socket.
It always exits 0 and prints nothing: a non-zero exit blocks the prompt and
stdout goes to the model. No `KAIRN_TAB`, no socket, bad JSON, timeout: do
nothing. Connect/write/read timeouts are 2 seconds.

`kairn/agent_event` is a JSON-RPC method of its own, not an MCP tool: it is
not listed to the model and not subject to the tool permission table. The
main thread binds the session id to the tab and saves `.kairn.state`.

### Hook installer

`kairn.json` and the patched `kairn-<name>.json` get a hook that runs
`[ -z "$KAIRN_TAB" ] || "<kairn>" --report-event; exit 0` on
`UserPromptSubmit`, `timeout` 5. Array form (`hooks: [{name: "kairn-prompt",
trigger: "UserPromptSubmit", action: {type: "command", command}}]`). A source
agent that already has hooks keeps them: array form, our entry (name
`kairn-prompt`) is replaced; 2.x object form, our command is added to
`userPromptSubmit` (replacing an earlier `--report-event` entry).

### Save on change

`.kairn.state` is written when a Kiro tab opens, closes, is renamed or gets a
session id, not only on exit. The registry keeps a dirty flag; a handler flushes
it once per tick (a session id from a hook is saved at once).

### Restore: placeholders, checked sessions, busy sessions

- Restored Kiro tabs are placeholders (`KiroDormantView`) showing the name,
  the session and the agent. Kiro starts in the tab (`TabPanel::replace_view`,
  same title and position) when the tab gets focus or a key
  (`kiro.lazy-restore on`, default); with `off` all start at once.
- At startup kairn asks `kiro-cli chat --list-sessions -f json` once, in the
  background (it takes over a second). A start waits for that list, at most
  5 s. A session the list does not have starts a new conversation, with a
  message; the session id is dropped. The same check applies when
  `M-x kiro --name X` reopens a closed X.
- A resumed tab whose Kiro exits within 20 s saying the session is open in
  another process ("active in another process", "still running") goes back to
  a placeholder with a note and is tried again after 3 s, at most 5 times.

### Restore (`kiro.restore`)

- `ids` (default): a tab with a session id starts with `--resume-id <id>`; a
  tab without one starts fresh (no resume arguments). Always `--agent=kairn`
  when none is given, `KAIRN_TAB` set to the saved id.
- `first`: the old behavior (`kiro.resume-first` for the first tab,
  `kiro.resume-rest` for the others).
- `none`: no resume arguments at all.

## Not in this slice

Dormant tabs, the `kiro-sessions` picker, `--resume-id=` completion (sessions
kairn never saw), validating ids against `--list-sessions`, the approval dialog
and context injection (later R2 items).
