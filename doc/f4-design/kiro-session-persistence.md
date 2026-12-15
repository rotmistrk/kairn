# Kiro session persistence (R2, first slice)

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

### Tab record (`KiroTabRegistry`)

One record per Kiro tab, in tab order: `{tab_id, title, session_id, agent}`. `tab_id`
is generated once (`t<time><counter>`) and never changes; the title changes on
rename. Lookup by title is kept for rename/close. `.kairn.state` stores
`{name (the title), session_id, tab_id, agent}`; old files without `tab_id` load
and get a fresh id, without `agent` they restart as the `kairn` agent. The
agent is the `--agent=` the tab was started with (`kairn-<name>` for patched
agents), so a restored tab runs the same agent.

### Launch (`M-x kiro`)

- `--name NAME` / `--name=NAME`: kairn consumes it (never passed to Kiro). The
  tab is titled `Kiro:NAME`. A name must be non-empty, without whitespace or
  `:`; a name already used by an open Kiro tab is an error.
- Without `--name`: `Kiro:<n>` as before.
- The child gets `KAIRN_TAB=<tab_id>` next to `KAIRN_MCP_SOCKET`.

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

### Restore (`kiro.restore`)

- `ids` (default): a tab with a session id starts with `--resume-id <id>`; a
  tab without one starts fresh (no resume arguments). Always `--agent=kairn`
  when none is given, `KAIRN_TAB` set to the saved id.
- `first`: the old behavior (`kiro.resume-first` for the first tab,
  `kiro.resume-rest` for the others).
- `none`: no resume arguments at all.

## Not in this slice

Dormant tabs, the `kiro-sessions` picker, `--resume-id=` completion, name as a
handle for saved sessions, validating ids against `--list-sessions`, the
approval dialog and context injection (later R2 items).
