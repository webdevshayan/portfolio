# Anti-Pattern: Deep Nesting

## Severity
Medium

## What it is
Control flow pyramids: functions with 5+ levels of if/for/switch nesting.

## Why it's bad
Each level multiplies the paths a reader must hold in their head. Bugs live in
the combination of branches, and nobody reviews the combination. The happy path
becomes invisible under layers of error handling.

## How to spot it
- A function whose closing braces form a pyramid when printed
- `if err != nil` blocks that wrap the entire rest of the function
- Loops containing conditionals containing loops containing conditionals
- More than ~4 indent levels in any function

## How to fix it
- Guard clauses / early returns: handle the error and `return` immediately
- Invert conditions: `if !ok { return err }` instead of `if ok { ...everything... }`
- Extract the inner block into a named function with honest inputs/outputs
- One loop body per concern: fetch, filter, transform, write — separate functions
- Detection: `agents-db/scripts/security/check-go` flags max nesting depth > 5
