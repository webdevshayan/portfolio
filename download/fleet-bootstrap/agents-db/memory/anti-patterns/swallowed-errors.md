# Anti-Pattern: Swallowed Errors

## Severity
High

## What it is
Errors are caught or received but never surfaced: assigned to `_`, caught with an
empty block, logged without context, or converted into a `null`/default silently.

## Why it's bad
The failure still happens, but nobody can see it or debug it. The system returns
wrong results instead of failing loudly. Silent data corruption follows.

## How to spot it
- `if err != nil { }` or `catch (e) { }` — empty handling
- `_ = doSomething()` where `doSomething` returns an error
- `catch { return null }` / `catch { return [] }` without logging or re-raising
- Logging `err` and then continuing as if nothing happened, without a decision
- Wrapping an error and dropping the original (`fmt.Errorf("%s", err)` loses `%w`)

## How to fix it
- Propagate: `return fmt.Errorf("loading user %d: %w", id, err)`
- If you truly must ignore an error, comment WHY and use an explicit ignore helper
- Log-and-continue is a decision — it needs a comment justifying the fallback
- Wire errors to central reporting (Sentry/equivalent) for unexpected classes
- Empty catch blocks fail review automatically in fleet scripts
