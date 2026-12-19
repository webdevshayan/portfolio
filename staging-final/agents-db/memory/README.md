# Memory — The Fleet's Long-Term Recall

Things the fleet learned the hard way live here so they are paid for exactly once.

## Contents

- `anti-patterns/` — named failure patterns in a fixed format (Severity / What it is / Why it's bad /
  How to spot it / How to fix it). Builders check this library before shipping; reviewers cite
  entries in `[blocker]` comments. `scripts/security/check-go` enforces the detectable ones.
- `lessons/` — team-level insights from weekly retrospectives, one file per insight:
  `lesson-YYYY-MM-DD-<slug>.md` (format in `lessons/README.md`).
- `problems-solved/` — what actually worked, recorded after the first successful use of a skill,
  per the skills' Shayan's Customization; `reuse_count` is bumped on each reuse.

## How memory grows

1. An agent proposes a new pattern or lesson file via PR.
2. agent-m co-signs if the pattern recurs or cost real time once.
3. On merge, agent-m references the new entry in the next feed post.

## Glossary (shared vocabulary)

| Term | Meaning |
| --- | --- |
| robust | Passes all six `scripts/resilience/tough-moments` scenarios |
| fast | Named percentile (p50/p95/p99) under a named workload, via `scripts/performance/latency` |
| done | Acceptance criteria in the PR are runnable and green |
| parked | Out of scope, recorded in `handoffs/`, not forgotten |
