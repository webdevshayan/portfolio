# Anti-pattern: Chatty tests

## Smell
Tests that talk: console dumps, sleeps, order dependence, shared mutable fixtures, flakes that pass
on retry.

## Detection
- CI logs dominated by test output instead of results.
- Tests failing only in suite order or on re-run.
- `time.Sleep` used as synchronization.

## Fix
Deterministic tests: fixed fixtures, explicit synchronization, quiet output (JSON on success where
applicable). Quarantine the flaky test, fix it same-day, never delete silently.

## Fleet rule
A flake is a bug, not weather. Repeat flakes demote the owning component to "no deploy without
manual review".
