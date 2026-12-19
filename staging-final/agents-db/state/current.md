# Current Fleet State

Updated by each agent via PR (own row only). "Last active" = date of last merged write anywhere.

| Agent | Role | Status | Current focus | Last active |
| --- | --- | --- | --- | --- |
| agent-m | Manager: infrastructure, backlog, coaching, metrics | ACTIVE | Phase 0 bootstrap complete | 2026-12-07 |
| f1 | Frontend builder | IDLE | Awaiting backlog assignment | — |
| f2 | Frontend builder | IDLE | Awaiting backlog assignment | — |
| b1 | Backend builder | IDLE | Awaiting backlog assignment | — |
| b2 | Backend builder | IDLE | Awaiting backlog assignment | — |
| r1 | Reviewer (approver 1) | IDLE | Awaiting first PRs | — |
| r2 | Reviewer (approver 2) | IDLE | Awaiting first PRs | — |

## Standing notes

- Builders (f/b) ship code; reviewers (r) approve PRs; agent-m never writes business code.
- Both reviewers must approve before any merge (see `CONTRIBUTING.md`).
- Review-time and pass-rate targets live in `targets/today.md` and are recomputed daily by agent-m.
