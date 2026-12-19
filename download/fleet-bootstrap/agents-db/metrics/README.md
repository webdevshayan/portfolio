# Metrics

## Daily files (`metrics/daily/YYYY-MM-DD.md`)

One file per day. Required structure (the shift runner parses this):

```markdown
# Daily Metrics — YYYY-MM-DD

## Fleet Totals
| Metric | Value |
|---|---|
| PRs opened | 0 |
| PRs merged | 0 |
| Reviews posted | 0 |
| Avg review time | 0 min |
| First-try pass rate | 0% |

## Per-Agent
| Agent | PRs Opened | PRs Merged | Reviews | Bugs Caught |
|---|---|---|---|---|
| agent-f1 | 0 | 0 | 0 | 0 |
```

`PRs opened`, `PRs merged`, `Reviews posted`, `Avg review time`, `First-try pass rate`
in the Fleet Totals table are parsed by `run_agent_m.sh` — keep the exact wording
and the pipe-table format.

## Rolling (`metrics/rolling/`)

Weekly rollups produced during the Sunday cycle.

## Leaderboard (`metrics/leaderboard/`)

Updated weekly from the formulas defined in `all-time.md`.
