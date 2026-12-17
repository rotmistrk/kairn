# Claude Code in kairn (R4)

Claude Code runs in a kairn terminal tab the way Kiro does: named, restored
across restarts, with a live status on the tab. Kairn writes nothing into the
user's repository or into `~/.claude`.

## Findings (Claude Code 2.1.x)

- Launch flags that replace Kiro's patched agent JSON:
  - `--session-id <uuid>`: kairn chooses the session id, so it knows the id
    before the first prompt. No hook is needed to learn it.
  - `--resume <id>`: resume a saved conversation.
  - `--settings <file>`: loads settings in addition to the user's. Kairn's
    hooks live in this file.
  - `--mcp-config <file>`: kairn's MCP server entry.
  - `--append-system-prompt-file <file>`: the kairn agent SOP.
  - `-n/--name`: session display name (the kairn tab name).
  - `--agent <name>`: the user's own agent; passed through untouched.
- Every hook gets JSON on stdin with `session_id` and `hook_event_name`, so
  `kairn --report-event` (R2) works unchanged.
- Hook events used: `SessionStart`, `UserPromptSubmit`, `PreToolUse`,
  `Notification`, `PermissionRequest`, `Stop`, `SessionEnd`.
- `PermissionRequest` fires when the permission prompt appears (exact
  "blocked"). The `Notification` `permission_prompt` type fires only after
  about 6 s.
- Raw PTY output at startup carries `OSC 7501;?` (the same capability probe
  Kiro sends) and focus-event mode `?1004h`, no title or status OSC. Status
  comes from hooks, not from the terminal stream.

## Design

An agent kind (`Kiro`, `Claude`) is stored with each registry entry. Per kind:

| Concern | Kiro | Claude |
|---|---|---|
| launch argv | `kiro-cli chat --agent kairn-x [--resume-id id]` | `claude --session-id id` or `--resume id`, `--settings`, `--mcp-config`, `--append-system-prompt-file`, `-n name` |
| session id | learned from `UserPromptSubmit` hook | chosen by kairn |
| status | `OSC 7501` | hooks (`UserPromptSubmit` busy, `Stop` idle, `PermissionRequest` blocked) |
| exited | `PtyTerminal::is_exited()` | same |

Generated files live under kairn's state directory
(`<state>/claude/<hash>/{settings.json,mcp.json,sop.md}`), rewritten at each
launch.

Hook command (same as Kiro): `[ -z "$KAIRN_TAB" ] || '<bin>' --report-event; exit 0`.
It never prints to stdout for Claude, because `UserPromptSubmit` stdout is added
to the prompt; context injection stays Kiro-only.

## Decisions made while building it

- A tab's session id is saved only after its first `UserPromptSubmit`. A
  conversation Claude has not written yet cannot be resumed (`--resume` of an
  id without a transcript fails), so an unused tab restarts with a new id.
- Claude tabs live in a second `KiroTabRegistry` (prefix `Claude:`), saved as
  `claude_tabs` in `.kairn.state`. Names, history size (`kiro.history`),
  eviction (`kiro.evict`), rename and completion work as for Kiro.
- Status: `PtyTerminal::apply_signal` (txv) takes the `AgentPhase` a hook event
  stands for; the badge, tab word, iTerm2 status and notifications then work
  as for Kiro. `PermissionRequest` gives "waiting" at once.
- The hook's tool detail (`Edit src/main.rs`) travels as `detail` in
  `kairn/agent_event` and shows as the agent activity.

## Verified with Claude Code 2.1.346

One `claude -p` run with `--settings` (hooks), `--session-id`, then
`--resume` of the same id: hooks from `--settings` fire (`SessionStart`,
`UserPromptSubmit`, `Stop`, `SessionEnd`) with that `session_id`, and the
resumed conversation remembers the first turn. A fake `claude` started by the
real kairn binary in a PTY showed the argument list, `KAIRN_TAB` and
`KAIRN_MCP_SOCKET`, the hooks reaching kairn, the saved session id, and a
restart resuming it.

## Commands and settings

- `M-x claude [--name N] [--new] [args...]`: same name rules as `M-x kiro`.
  An own `--resume`, `--continue` or `--session-id` in `args` replaces kairn's.
- `claude.cmd` (default `claude`), `claude.sop on|off` (default on).

## Out of scope

Answering permission prompts from kairn; `claude -p` headless runs; IDE lock
files under `~/.claude/ide/`.
