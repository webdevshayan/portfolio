# Anti-Pattern: Swallowed Errors

## Severity
High

## What it is
Failures vanish: empty catch blocks, `_ = err`, `except: pass`,
log-and-continue on fatal paths.

## Why it's bad
A bug becomes a mystery: state is wrong with no visible cause, and the trail
ends where the error was discarded. Silent failure is the most expensive kind.

## How to spot it
- `scripts/security/check-go` rules: `empty-nil-check`, discarded error values
- Stack traces that end nowhere; state that "goes bad" with no logged cause

## How to fix it
- Wrap errors with context as they cross boundaries; handle or propagate, never discard
- Use sentinel or typed errors where callers branch on failure kind
- Fail fast on programmer errors; retry only transient external failures, bounded
