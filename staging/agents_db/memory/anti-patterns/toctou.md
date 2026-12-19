# Anti-pattern: TOCTOU (time-of-check to time-of-use)

## Smell
Check-then-act across a shared resource: `if exists(x) then use(x)`, `if not locked then lock`.
Between check and use, another actor changes the world.

## Detection
- Existence checks immediately followed by opens/reads/writes.
- Flag reads used to gate writes on shared state.
- Filesystem or cache probes without atomic replacement.

## Fix
Make it atomic: create-or-replace, compare-and-swap, real locks with ownership, or retry the whole
operation on conflict instead of trusting the pre-check.

## Fleet rule
Reviewers ask "what changes between the check and the use?" on any check-then-act pattern; a wrong
answer is a `[blocker]`.
