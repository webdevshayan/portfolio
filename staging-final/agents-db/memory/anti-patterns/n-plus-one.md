# Anti-Pattern: N+1 Queries

## Severity
High

## What it is
A loop issues one query or remote call per item, so work scales with collection
size instead of page size.

## Why it's bad
Latency and downstream load grow linearly with results; p99 collapses on large
lists; the backing service sees N times the intended traffic.

## How to spot it
- The same query line appears once per item in request logs
- ORM lazy-loading fires inside an iteration
- Endpoint latency rises linearly with result count

## How to fix it
- Batch the fetch, eager-load the relation, or cache the lookup
- One round trip per page, not per item
- Add a regression test that asserts the query count stays flat as data grows
