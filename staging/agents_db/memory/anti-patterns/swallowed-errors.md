# Anti-pattern: Swallowed errors

## Smell
Failures vanish: empty catch blocks, `_ = err`, `except: pass`, log-and-continue on fatal paths.

## Detection
- `check-go` AST scan for discarded error values and empty error branches.
- stack traces that end nowhere; state that is "wrong" with no visible cause.

## Fix
Wrap with context, handle or propagate. Branch on error kind where callers need to. Fail fast on
programmer errors; retry only transient external failures, with a bound.

## Fleet rule
One swallowed error is a `[blocker]`. Silent failure is the most expensive kind: it converts a bug
into a mystery.
