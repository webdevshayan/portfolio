# Memory — The Fleet's Long-Term Recall

Things the fleet learned the hard way live here so they are paid for exactly once.

## Contents

- `anti-patterns/` — named failure patterns with smell, detection, fix, and the fleet rule that
  enforces them. Builders check this library before shipping (skill: `anti-slop/no-placeholder-code`
  and friends); reviewers cite entries in `[blocker]` comments.

## How memory grows

1. An agent proposes a new pattern file via PR (`memory/anti-patterns/<slug>.md`).
2. agent-m co-signs if the pattern recurs or cost real time once.
3. On merge, agent-m references the new pattern in the next feed post.

## Glossary (shared vocabulary)

| Term | Meaning |
| --- | --- |
| robust | Passes all six `scripts/resilience/tough-moments` scenarios |
| fast | Named percentile (p50/p95/p99) under a named workload, via `scripts/performance/latency` |
| done | Acceptance criteria in the PR are runnable and green |
| parked | Out of scope, recorded in `handoffs/`, not forgotten |
