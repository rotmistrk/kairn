# Kiro:Q — Prompt Queue Worker Session

## Summary

A dedicated kiro tab (`Kiro:Q`) that processes prompts from a filesystem queue.
User writes prompts as markdown files, submits them, and the worker session
picks them up automatically. Approvals happen in the visible TUI tab.

## Folder Structure

```
.kairn/prompts/
  planned/       # Drafts — user writes here
  pending/       # Submitted — kiro picks up next
  inflight/      # Kiro is working on this one
  done/          # Completed — response appended
```

Lifecycle: `planned → pending → inflight → done`

## Prompt File Format

```markdown
---
id: 2024-06-06-001
created: 2024-06-06T10:30:00
context: src/handler_open.rs
---

Refactor this to use the new broker pattern.

---
## Response

[kiro appends here when done]
```

## UX

- No new tree tab — prompts visible in file tree under `.kairn/prompts/`
- Status bar indicator: `⏳2 📤1 ✓5` (pending, inflight, done counts)
- Commands:
  - `:prompt` — create new prompt file (opens in editor)
  - `:submit` — move current prompt from planned → pending
  - `:prompts` — focus `.kairn/prompts/` in file tree

## Worker Tab (Kiro:Q)

- A kiro-cli session in a vterm tab, visible in tools panel
- Auto-starts when items enter `pending/`
- Kairn injects prompt text into the session via terminal input
- User sees kiro working, approves tool use in the TUI as usual
- On completion, kairn moves file to `done/`, appends response
- Tab can be backgrounded; brought to front on approval-needed (notification)

## MCP Tools (for the worker agent)

```
kairn_queue_poll      → returns next pending item, moves to inflight
kairn_queue_complete  → appends response, moves to done
kairn_queue_status    → returns {planned, pending, inflight, done} counts
```

The worker agent also uses existing tools (get_tab_content, edit_buffer,
run_build, etc.) for the actual work.

## Agent Definition

The Kiro:Q session uses a specific agent with system instructions:

```
You are a queue worker. Your loop:
1. Call kairn_queue_poll to get the next pending prompt
2. Read the prompt and load referenced context files
3. Do the work (edit files, run tests, etc.)
4. Call kairn_queue_complete with your response summary
5. Repeat from step 1
```

## Implementation Plan

1. Create `.kairn/prompts/` folder structure on first use
2. Add `:prompt`, `:submit`, `:prompts` commands
3. Add `kairn_queue_poll`, `kairn_queue_complete`, `kairn_queue_status` MCP tools
4. Add status bar indicator (prompt queue counts)
5. Add Kiro:Q tab spawning logic (start on first pending item)
6. Add prompt injection into Kiro:Q terminal
7. Add completion detection (kiro calls queue_complete → move file)
8. Write agent definition file for the worker
