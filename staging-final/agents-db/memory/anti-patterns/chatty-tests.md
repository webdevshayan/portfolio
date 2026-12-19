# Anti-Pattern: Chatty Tests

## Severity
Medium

## What it is
Tests that talk and wobble: console dumps, sleeps as synchronization, order
dependence, shared mutable fixtures, flakes that pass on retry.

## Why it's bad
CI signal drowns in noise; each flake trains the team to ignore red; reruns
mask real failures.

## How to spot it
- CI logs dominated by test output instead of results
- Tests failing only in suite order or on re-run
- `time.Sleep` standing in for synchronization

## How to fix it
- Deterministic fixtures; explicit synchronization; quiet output
- Quarantine the flaky test and fix it same-day; never delete it silently
- A flake is a bug, not weather
