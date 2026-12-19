# Scheduling Agent M — sample configs

Agent M runs 3 shifts/day: 06:00, 14:00, 22:00 UTC.

RULE: the token NEVER appears in a crontab line, a workflow file, or a chat
payload. It must come from the environment of the process that launches
run_agent_m.sh.

## Option A (recommended): GitHub Actions scheduled workflow

Store the token as a repo secret (Settings -> Secrets and variable -> Actions,
name: FLEET_TOKEN) in a small private "runner" repo, with .github/workflows/
agent-m.yml:

```yaml
name: agent-m-shift
on:
  schedule:
    - cron: "0 6,14,22 * * *"
  workflow_dispatch: {}
permissions: {}
jobs:
  shift:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Run agent-m shift
        env:
          GH_TOKEN: ${{ secrets.FLEET_TOKEN }}
        run: bash run_agent_m.sh
```

Notes: the workflow has `permissions: {}` so the Actions token itself is
powerless — only your stored PAT (rotated every 90 days) acts. Copy
run_agent_m.sh into that runner repo or fetch it from webdevshayan/skills.

## Option B: local cron + protected env file

1. Put the token in a root-owned file with 0600 perms, e.g. /etc/fleet.env:
   `GH_TOKEN=<fresh token>`
2. Wrapper script /usr/local/bin/agent-m-shift.sh (0750):

```bash
#!/usr/bin/env bash
set -a
source /etc/fleet.env   # 0600, root-owned
set +a
exec bash /opt/fleet/run_agent_m.sh >> /var/log/agent-m.log 2>&1
```

3. Crontab (`crontab -e`) — no token inline:

```
0 6,14,22 * * * /usr/local/bin/agent-m-shift.sh
```

## Hygiene checklist (every 90 days)

- Rotate GH_TOKEN: revoke old at github.com/settings/tokens, create new with
  minimum scopes (repo scope for these two repos only, classic PAT, or fine-
  grained scoped to webdevshayan/skills + webdevshayan/agents-db).
- Update /etc/fleet.env or the Actions secret with the new token.
- Run `gitleaks detect --no-git --redact` on any machine that ever touched the
  old token.
- If a token ever appears in a log, a chat, or a commit: revoke IMMEDIATELY.
