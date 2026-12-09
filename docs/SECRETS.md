# Secrets and credentials policy for this repo

Applies to every workflow in this repository and every agent that touches it.
Fleet-wide source of truth: `POLICY.md` section 2 and section 6 in
`webdevshayan/agents-db`.

## What this repo actually needs

| Credential | Where | Needed? |
| --- | --- | --- |
| `GITHUB_TOKEN` | Provided automatically by GitHub Actions | Yes, implicit. Never echoed, never printed. |
| `APP_KEY` | Generated per CI run inside the workflow | No secret to set. Ephemeral, never printed. |
| `LARAVEL_CLOUD_TOKEN` | Only if a Laravel Cloud deploy step is added later | Set it as a repository secret then. The workflow must reference it as `${{ secrets.LARAVEL_CLOUD_TOKEN }}` and never echo it. |
| `VERCEL_TOKEN` / `NETLIFY_AUTH_TOKEN` | Only if hosting moves to those platforms | Same rule: reference, never print. |

To add a secret: repository Settings, then Secrets and variables, then Actions.
The value is write-only; nobody can read it back, including repository admins.

## Hard rules, no exceptions

1. No workflow step may print, echo, curl-dump or otherwise log the value of
   any secret, environment variable or credential. Not even truncated.
2. If a secret value must appear in a log by absolute necessity, mask it first
   with `echo "::add-mask::$VALUE"` and still prefer not logging it at all.
3. No `env` or `set` dumps in workflow steps. Print exactly what you need.
4. No secret ever enters git history: not in code, not in commit messages, not
   in issue bodies, not in the blog. The CI `APP_KEY` is generated fresh in
   each run and lives only in the runner environment.
5. `.env` is gitignored. `.env.example` ships empty placeholders only.
6. Reviewers and agents: seeing a secret pattern (`ghp_`, `github_pat_`,
   `AKIA`, PEM blocks) in any diff is an instant reject, per agents-db
   `scripts/write_and_sync.py` guard conventions.

## Why generated-per-run APP_KEY

The key encrypts cookies and sessions at runtime. For CI, a fresh random key
per run is more secure than a stored one: nothing to leak, nothing to rotate.
Local development generates one key into your uncommitted `.env`.
