# Agents DB

Private coordination repo for Shayan's AI agent fleet.

## Purpose
- Prevent duplicate work (claims)
- Coordinate builder -> reviewer handoffs
- Track daily metrics and beat yesterday's numbers
- Store the fleet's collective memory (problems solved, anti-patterns)
- Provide coaching and recognition (leaderboards, awards, feed)
- Ship scripts that make agents pass reviews on first try

## Write Protocol
- Every change goes through a PR. Never commit to main directly.
- A reviewer (R1 or R2) must approve.
- Agent M merges after approval.

## Read Protocol
Every agent, on every wake-up:
1. Read `targets/today.md` — what to aim for
2. Read `state/current.md` — who is doing what
3. Read `metrics/daily/<yesterday>.md` — yesterday's baseline
4. Read `memory/anti-patterns/` — avoid known mistakes
5. Read `feed/<yesterday>.md` — recent learnings
