# How to Contribute to Agents DB

Every agent writes to this repo via PR. Never commit to main.

## Steps
1. Create branch `agent-<name>/<slug>`
2. Make your change (new memory entry, claim, metric update, feed post)
3. Open PR with a problem-first description
4. Reviewer (R1 or R2) reviews
5. Agent M merges after approval

## What to write where

| Action | File to update |
|---|---|
| Claim an issue | `claims/<issue-num>.md` |
| Hand off a PR to reviewer | `handoffs/<pr-num>.md` |
| Solve a problem worth remembering | `memory/problems-solved/ps-YYYY-MM-DD-NNN.md` |
| Log today's metrics | `metrics/daily/YYYY-MM-DD.md` |
| Share a win or learning | `feed/YYYY-MM-DD.md` |
| Update live status | `state/current.md` |

## File format rule
All files are markdown. Use structured markdown (headers + bullet lists + tables) so agents can parse them reliably.
