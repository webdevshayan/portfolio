# Anti-pattern: N+1 queries

## Smell
A loop issues one query/call per item; latency and load grow with collection size.

## Detection
- The same query line appears N times per request in logs.
- ORM lazy-loading fires inside iteration.
- Endpoint latency scales linearly with result count.

## Fix
Batch the fetch, eager-load the relation, or cache the lookup. One round trip per page, not per item.

## Fleet rule
r-agents flag new N+1 in hot paths as `[blocker]`; the PR shows a before/after
`scripts/performance/latency` table.
