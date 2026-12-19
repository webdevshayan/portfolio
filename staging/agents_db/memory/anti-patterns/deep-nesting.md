# Anti-pattern: Deep nesting

## Smell
Arrow-shaped code: four or more levels of if/loop indentation; conditions that span two screens.

## Detection
- Readability: the reviewer must scroll sideways to read the condition.
- Counted: nesting depth > 3 in a function body.

## Fix
Guard clauses and early returns for the invalid paths; extract the inner body into a named function;
invert conditions to reduce arrow count.

## Fleet rule
Reviewers `[nit]` depth 4, `[blocker]` depth 6+. Extraction names state intent, satisfying
`anti-slop/naming-hygiene` at the same time.
