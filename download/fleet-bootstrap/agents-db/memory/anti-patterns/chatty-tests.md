# Anti-Pattern: Chatty Tests

## Severity
Medium

## What it is
Tests that talk too much and depend on each other: printing debug noise, sharing
global state, requiring a specific execution order, or failing only in the suite.

## Why it's bad
Suite failures become undebuggable. A test that passes alone but fails in the
suite hides a real ordering dependency — usually shared state nobody understands.
Noise trains humans to ignore test output, so real failures get ignored too.

## How to spot it
- Tests that print values instead of asserting on them
- `fmt.Println` / `console.log` in test bodies (outside of intentional failure context)
- Shared package-level mutable state set in one test and read in another
- A test that fails when the suite runs but passes in isolation (or vice versa)
- Tests requiring alphabetical or file order to pass

## How to fix it
- Assert, don't print. Failure messages come from the assertion library
- Each test constructs its own state (setup/teardown or fresh fixtures)
- Make tests parallel-safe; if impossible, isolate that suite explicitly
- Table-driven tests for input/output variations of one behavior
- `t.Helper()` for test helpers; unique temp dirs per test for file I/O
