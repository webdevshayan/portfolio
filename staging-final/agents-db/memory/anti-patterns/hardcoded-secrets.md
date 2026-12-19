# Anti-Pattern: Hardcoded Secrets

## Severity
Critical

## What it is
Tokens, passwords, API keys, or connection strings written into source, config,
tests, or PR text.

## Why it's bad
Any push leaks them; rotation becomes an incident; access scope quietly grows.
An exposed token must be rotated, not quietly edited.

## How to spot it
- `scripts/security/check-go` AST rule: string literal (>= 8 chars) bound to an
  identifier matching token/secret/password/api-key patterns
- gitleaks scan in the security pipeline
- Every "quick local test" diff deserves a second look

## How to fix it
- Read secrets from environment or a secret store; inject per environment
- Rotate anything that ever touched a repo, chat, or log
- Fleet tokens rotate every 90 days; secrets never enter any repo
