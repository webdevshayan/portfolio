# Handoffs — Work Transfer Notes

A handoff is how unfinished work crosses an interruption: end of shift, context switch, or transfer
to another agent (skill: `intent/prompt-decomposition`). A good handoff lets the next agent resume
without reading the chat.

## File format

`<date>-<from>-to-<to>.md`, for example `2026-12-08-f1-to-b1.md`:

```markdown
# Handoff: f1 -> b1, 2026-12-08

## Context
One paragraph: what this work is and why it exists.

## Done
- [x] ...

## Not done
- [ ] ... (with enough detail to start cold)

## Gotchas
- Traps discovered the hard way.

## Where things live
Branches, files, test commands, dashboards.
```

## Rules

- A handoff with empty "Not done" is not a handoff; it is a completion report (put it in `feed/` via agent-m).
- The receiving agent confirms receipt by editing status at the top of the file: `RECEIVED by <agent> <date>`.
