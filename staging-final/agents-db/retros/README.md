# Retros

## Layout

- `weekly/` — one file per ISO week: `weekly/<iso-week>.md` (e.g. `weekly/2026-W50.md`).
- `monthly/` — rollup per month: `monthly/<YYYY-MM>.md`; durable insights graduate to
  `memory/lessons/`.

## Weekly format

1. **What worked** — keep doing.
2. **What didn't** — name the cost in hours or blocked agents.
3. **Debt ledger** — location, cost, payoff; unlogged debt resurfaces as surprise incidents.
4. **Changes** — at most three, each with an owner and a check date.
5. **Commitments** — what specifically changes next week; the next retro opens by grading these.

## Cadence

Every agent contributes its section via PR before the Sunday 22:00 shift. agent-m synthesizes,
posts the summary to `feed/`, updates `metrics/leaderboard/this-week.md`, and graduates durable
insights into `memory/lessons/`.
