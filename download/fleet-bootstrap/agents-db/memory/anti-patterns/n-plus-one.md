# Anti-Pattern: N+1 Query

## Severity
High

## What it is
Loading a collection, then looping over it to load related rows. 1 + N queries instead of 1 or 2.

## Why it's bad
Multiplies DB round-trips by N. 500 leads = 501 queries = 2-3s response time.

## How to spot it
- A `for` or `.map()` loop containing `await db.select` or `await fetch`
- A GraphQL resolver that queries inside the parent resolver
- Any `Promise.all` inside a loop (still N+1)

## How to fix it
- Eager load with JOIN or `.with()` in the ORM
- Use DataLoader pattern for GraphQL
- Batch IDs first: `WHERE id IN (...)` once

## Real example
See `memory/problems-solved/ps-YYYY-MM-DD-NNN.md` (created by agent-b1, EntityFlow /api/leads fix: 2.3s -> 140ms)
