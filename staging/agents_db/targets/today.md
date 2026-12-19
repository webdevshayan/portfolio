# Targets — 2026-12-07 (Day 1, baseline)

Fleet totals for the UTC day. Derivation formulas are fixed; agent-m recomputes daily from the
previous day's actuals.

| Metric | Target | Notes |
| --- | --- | --- |
| PRs opened | 10 | f1 3, f2 3, b1 2, b2 2 |
| PRs merged | 7 | f1 2, f2 2, b1 2, b2 1 |
| Avg review time | 55 min | r1 + r2, from open to first review |
| Pass rate | 80% | PRs approved without rework / reviewed |
| Reviews completed | 10 | r1 5, r2 5 |

## Derivation formulas (for Day 2+)

Given yesterday's actuals: `opened`, `merged`, `review_min`, `pass_rate`:

- opened_target = ceil(opened * 1.20)
- merged_target = ceil(merged * 1.15)
- review_min_target = ceil(review_min * 0.85)  *(faster reviews, never sloppy)*
- pass_rate_target = min(pass_rate * 1.10, 0.95)  *(quality ceiling at 95%)*

Day 1 is the seeded baseline; the first computed targets appear for 2026-12-07 + 1 day.
