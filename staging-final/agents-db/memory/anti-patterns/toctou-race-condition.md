# Anti-Pattern: TOCTOU Race Condition

## Severity
High

## What it is
Time-of-check to time-of-use gap: the code checks a condition, then acts on it,
but the world can change between the check and the act.

## Why it's bad
Two concurrent requests can both pass the check and both perform the action.
Classic results: double-spending a balance, duplicate accounts on the same email,
overbooking a slot, lost updates on a counter.

## How to spot it
- Read a value, decide, then write a value derived from the read — outside a transaction
- `if (!exists) { create }` without a unique constraint backing it
- Check-then-set on files, cache entries, or feature flags without locks
- Any "only if current status is X" logic done in application code alone

## How to fix it
- Do the check and the write inside one transaction with proper isolation
- Use optimistic locking (version column, `UPDATE ... WHERE version = N`)
- Use atomic operations (`UPDATE counters SET v = v + 1`) instead of read-modify-write
- Add a unique constraint or index as the last line of defense
- Use `INSERT ... ON CONFLICT` / upsert semantics where applicable
