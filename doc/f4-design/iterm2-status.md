# kairn status to iTerm2 (R3)

kairn tells the terminal it runs in (iTerm2) what its Kiro tabs do.

## What is sent

| Sequence | When |
|---|---|
| `OSC 9;4;4` (paused, yellow bar) | a Kiro tab waits for you (approval prompt) |
| `OSC 9;4;2` (error) | otherwise, a Kiro tab reports an error |
| `OSC 9;4;3` (indeterminate) | otherwise, a Kiro tab is working |
| `OSC 9;4;0` (clear) | nothing of the above; also when kairn exits |
| `OSC 9;kairn: Kiro:review finished` (and `… is waiting for you`, `… reports an error`) | a tab changes to that state while kairn's window is not focused |
| `OSC 1337;SetUserVar=kairn_status=<base64>` | the status text changes: `1 waiting, 2 working, 1 done` (empty: none) |

The bar is sent when it changes and again every 10 s while it is not clear:
iTerm2 hides a bar after 15 s without an update. Only Kiro tabs count (a
failed `ls` in a shell tab is not an error of kairn). In iTerm2, show the
status with a status-bar component "Interpolated String" `\(user.kairn_status)`.

## Focus

The backend turns on focus reporting; a focus change of the terminal becomes
`CM_FOCUS_CHANGED`. kairn notifies only while unfocused; before the terminal
ever reported its focus, kairn does not notify. Focus changes are also passed
on to the programs in terminal tabs that asked for them (`CSI ?1004h`; Kiro
does): `ESC [ I` / `ESC [ O`.

## tmux and ssh

ssh passes everything through. Inside tmux (`$TMUX`) every sequence is wrapped
for passthrough (`ESC P tmux; … ESC \`). tmux drops them unless
`set -g allow-passthrough on`, and forwards focus only with
`set -g focus-events on`; kairn cannot read tmux options, so it says this once
in the message ring.

## Setting

`terminal.iterm2 = auto|on|off` (default `auto`: on when `LC_TERMINAL=iTerm2`
or `TERM_PROGRAM=iTerm.app`; inside a long-lived tmux these can be stale).
Output goes to `/dev/tty`, like the window title.

## Not done

Tab colour (`OSC 6`): it needs RGB values, and the palette's badge colours are
ANSI indices; hard-coded colours are not allowed.
