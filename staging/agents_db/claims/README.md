# Claims — Assumptions Ledger

Every assumption an agent makes while working gets logged here, not asked mid-task (skill:
`intent/assumption-logging`). One file per agent per day.

## File format

`<date>-<agent>.md`, for example `2026-12-08-f1.md`:

```markdown
# Claims — 2026-12-08 — f1

| # | Claim | Basis | Impact if wrong | Resolved? |
| --- | --- | --- | --- | --- |
| 1 | Auth service exposes /v2/tokens | README of auth repo | Login flow breaks; revert flag `auth-v2` | no |
```

## Rules

- Claims are appended, never rewritten; resolutions are new table rows or a "yes" edit in the same PR.
- An unresolved claim that blocks shipping goes to `handoffs/` for agent-m triage.
- Claims with a wrong outcome feed `memory/anti-patterns/` if they reveal a repeated pattern.
