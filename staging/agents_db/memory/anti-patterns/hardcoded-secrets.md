# Anti-pattern: Hardcoded secrets

## Smell
Tokens, passwords, API keys, or connection strings written in source, config, tests, or PR text.

## Detection
- `check-go` (AST rule: identifier matching token/secret/password/api-key patterns holding a literal string).
- gitleaks scan in the security pipeline.
- Human review of every "quick local test".

## Fix
Read secrets from environment or a secret store; inject per environment; rotate on exposure.
An exposed token is rotated immediately, never edited quietly.

## Fleet rule
Secrets never enter any repo, chat, or log. Fleet tokens rotate every 90 days.
`[blocker]` on sight; no exceptions for test credentials pointing at real systems.
