# Terminal signals (OSC in)

Status: R1 of the 2026-12 plan. Parse OSC sequences that programs in a PTY tab
emit, and show them on the tab: exact busy/idle/done, progress, failed command,
notifications.

## Findings (Kiro 3.10.2, interactive PTY)

- Always: `OSC 7501;state=idle|working|done:app=kiro-cli` (private, undocumented).
- Only when the child believes it runs in iTerm2: `OSC 9;4;3` while working and
  `OSC 9;4;0` to clear. Same information as `working`; kairn does not fake iTerm2.
- Never seen: BEL, `OSC 0/2` title, `OSC 133`, `OSC 7`, `OSC 1337`.
- Kiro asks `OSC 11;?` (background colour) and enables focus reporting (`CSI ?1004h`).

## Waiting for approval (verified, kiro-cli 3.10.3)

When Kiro shows its tool-approval prompt it sends `state=blocked:kind=permission`;
when answered, `working` again, then `done`. Before blocking it sends
`state=working:msg=<base64>` with what it is about to do ("Running Create the
made-by-kiro file"). No hook is needed for this. A blocked agent shows the
`NeedsInput` badge; when the tab is not focused, one notification per wait goes
to the message ring: `<tab>: waiting for approval: <activity>` (`waiting for
you` for other kinds). The activity is kept until the turn ends (`done`/`idle`).

Kiro's `PermissionRequest` hook also fires (with the exact command) and could
answer allow/deny; kairn does not use it.

## Sequences parsed

| Sequence | Signal |
|---|---|
| `OSC 7501;state=idle\|working\|done[:app=NAME]` | `AgentState(Idle\|Working\|Done)` |
| `OSC 7501;state=blocked[:kind=permission]` | `AgentState(Blocked(Permission\|Other))` |
| `msg=BASE64` in an `OSC 7501` | `AgentActivity(text)`, sent before the state |
| `OSC 9;4;ST[;PR]` (ST 0 clear, 1 percent, 2 error, 3 indeterminate, 4 paused) | `Progress(..)` |
| `OSC 9;TEXT` (TEXT not starting with `4;`) | `Notify{title: None, body}` |
| `OSC 777;notify;TITLE;BODY` | `Notify{title, body}` |
| `OSC 1337;Notification=message=B64;title=B64` | `Notify{title, body}` |
| `OSC 133;A`/`B`/`C`/`D[;N]` | `Prompt(Start\|CommandStart\|CommandExecuted\|CommandFinished(N))` |
| `OSC 7;file://HOST/PATH` and `OSC 1337;CurrentDir=PATH` | `Cwd(PATH)` |
| BEL (0x07) outside an OSC | `Bell` |
| `OSC 0`/`OSC 2` | title (unchanged, existing path) |
| anything else | ignored, never drawn |

`OSC 11;?` is answered with the terminal background when one is configured
(`TermBuf::set_background_report`). Without a configured colour it is ignored.

Percent values are clamped to 0..=100. Malformed numbers make the sequence
ignored, never an error. Notification text is limited to 512 characters.

## State model (`PtyTerminal`)

`TerminalSignals` folds signals into: the last agent phase, the progress state,
the last command exit status, a `done_unseen` flag, an unread notification
counter and a queue of notifications not yet shown.

Badge precedence (highest first), `SignalBadge`:

1. `Error` (progress error, or the last command failed)
2. `NeedsInput` (progress paused, or the agent is blocked)
3. `Working` (agent working, progress indeterminate, or percent)
4. `Unread` (unseen done, or unread notifications)
5. `Idle` (an explicit idle/done was seen and nothing is pending)

No explicit signal seen: no signal badge; kairn keeps the tty-activity spinner
as fallback. Explicit signals win over tty activity. A progress `Clear` alone is
not explicit; once a program reported any progress or state, `Clear` leaves it
`Idle`. A running shell command (`133;C` until `133;D`) counts as working.

Focus: when the terminal view gets focus, `done_unseen` and the unread counter
are cleared. A `Done` that arrives while the view is focused is not unseen.

A failed command (`133;D;N`, N != 0) shows `Error` until the next prompt start
(`133;A`) or command start (`133;C`).

## kairn side

- `handler_badges_pty` asks each `PtyTerminal` for its `SignalBadge` first.
- Badge glyphs come from `Glyphs` (`signal_error ✗`, `signal_input ⏸`, `signal_unread ◆`);
  styles from `BadgePalette` (`error`, `attention`, `unread`). Unread shows the count.
- The status bar shows no unread count yet; the message ring has the text.
- Notifications are drained each tick into the message ring
  (`Message::info("term", text)`).
- Tab titles are not changed by this feature.

## Out of scope (later rounds)

Hook events and session ids (R2), emitting aggregate state to the outer
terminal (R3), Claude (R4).
