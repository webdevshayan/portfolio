# Anti-Pattern: Hardcoded Secrets

## Severity
Critical

## What it is
API keys, tokens, passwords, or connection strings written directly into source code.

## Why it's bad
- Once committed, the secret is in Git history forever
- Bots scan every GitHub commit within minutes of push
- A leaked GitHub PAT gives attacker full repo access
- A leaked AWS key can cost thousands in minutes

## How to spot it
Regex patterns:
- `ghp_`, `github_pat_`, `gho_` (GitHub tokens)
- `sk-` (OpenAI keys)
- `AKIA` (AWS access keys)
- `-----BEGIN` (private keys)
- `password=`, `api_key=`, `secret=` followed by a string literal

## How to fix it
1. Rotate the leaked key immediately (assume it's compromised)
2. Move to env var: `os.Getenv("API_KEY")` / `process.env.API_KEY`
3. Add `.env` to `.gitignore`
4. Run `gitleaks detect` before every commit

## Detection tool
`agents-db/scripts/security/check-go` and `/check-ts` catch this automatically.
