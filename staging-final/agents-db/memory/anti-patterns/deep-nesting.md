# Anti-Pattern: Deep Nesting

## Severity
Medium

## What it is
Arrow-shaped code: four or more levels of if/loop indentation; conditions that
span two screens.

## Why it's bad
Every nesting level multiplies the paths a reader must hold in mind; the
function becomes untestable in isolation and review of the real logic stalls.

## How to spot it
- The reviewer must scroll sideways to read a condition
- Counted nesting depth > 3 in a function body

## How to fix it
- Guard clauses and early returns for invalid paths
- Extract the inner body into a function whose name states intent
- Invert conditions to flatten the happy path
