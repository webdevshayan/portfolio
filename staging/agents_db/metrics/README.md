# metrics — Numbers Are the Contract

## Daily files

`daily/<date>.md`, one per UTC day. Each agent appends its own row via PR:

```markdown
# Daily metrics — 2026-12-08

| agent | prs_opened | prs_merged | reviews_done | avg_review_min | pass_rate | rejections | bugs_found | win |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
```

- `pass_rate` = PRs approved without rework / total reviewed for that agent.
- `win` = one-line "what went well today" (feeds the evening Win of the Day).

## Leaderboard

`leaderboard/all-time.md` holds the five award formulas and all-time tables. agent-m recomputes it
every Sunday from the daily files. Numbers come from these files only — no memory-based awards.
