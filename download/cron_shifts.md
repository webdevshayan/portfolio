# agent-m Cron Shifts — registered in the runtime scheduler (2026-12-11)

> REGISTERED. The cron/schedule tool accepted the three shift jobs (six-field
> cron expressions, per-job timezone). Times moved from the old 06/14/22 UTC
> spec into PKT work hours so they coexist with the standing PKT law jobs and
> never violate the 21:00 PKT hard stop:
>
> | Job (scheduler name) | ID | Fires | Runner args | Role |
> | --- | --- | --- | --- | --- |
> | cron-shift-morning-1100 | 570954 | 11:00 PKT daily | `--hour 6` | morning targets |
> | cron-shift-midday-1300 | 570956 | 13:00 PKT daily | `--hour 14` | midday check-in |
> | cron-shift-evening-2030 | 570955 | 20:30 PKT daily | `--hour 22` | evening wrap |
>
> Correction logged: the old note below claimed the runner auto-picks the role
> from the current UTC hour — false. `shift_runner.py` requires explicit
> `--hour` and `--date`; every payload now passes them. Dry-run verified
> (midday, 2026-12-11: computed 0 open PRs, 6 missing metric rows, PR path
> agent-m/midday-2026-12-11, writes skipped).

## Token handling (single source of truth)

The token lives ONLY in the protected secrets store:

- Path: `/home/z/my-project/.secrets/github_token`
- Perms: `0600` file, `0700` dir, git-ignored via `.secrets/` in `.gitignore`
- `run_agent_m.sh` auto-loads it on every shift — no export needed, nothing
  inline in any crontab line, payload, or file.

To rotate: overwrite that file with the new token (`chmod 600` after), done —
every shift picks it up automatically. Rotation cadence: 90 days.

## Shift payloads (exact format requested)

### Morning shift — 11:00 PKT (targets from yesterday's actuals)

```bash
bash /home/z/my-project/scripts/run_agent_m.sh python3 /home/z/my-project/scripts/shift_runner.py --hour 6 --date "$(date -u +%F)"
```

### Midday shift — 13:00 PKT (metrics check-in, stale-PR unblock)

```bash
bash /home/z/my-project/scripts/run_agent_m.sh python3 /home/z/my-project/scripts/shift_runner.py --hour 14 --date "$(date -u +%F)"
```

### Evening shift — 20:30 PKT (Win of the Day, coaching; Sunday: retro + leaderboard)

```bash
bash /home/z/my-project/scripts/run_agent_m.sh python3 /home/z/my-project/scripts/shift_runner.py --hour 22 --date "$(date -u +%F)"
```

The role comes from the explicit `--hour` argument (6=morning, 14=midday,
22=evening; see mapping in shift_runner.py main()), NOT from wall-clock
detection. The token is loaded from the secrets file by the runner itself.

## If you use a standard crontab instead

No token inline — the runner reads the secrets file:

```cron
0 6 * * *   bash /home/z/my-project/scripts/run_agent_m.sh >> /home/z/my-project/.agent-m-state/shift.log 2>&1
0 14 * * *  bash /home/z/my-project/scripts/run_agent_m.sh >> /home/z/my-project/.agent-m-state/shift.log 2>&1
0 22 * * *  bash /home/z/my-project/scripts/run_agent_m.sh >> /home/z/my-project/.agent-m-state/shift.log 2>&1
```

## What each shift does

| Time (PKT) | Job ID | Shift | Writes (always via `agent-m/<slug>` PR) |
| --- | --- | --- | --- |
| 11:00 | 570954 | morning | `targets/today.md` (formulas: opened ×1.20, merged ×1.15, review ×0.85, pass min(×1.10, 0.95)) + empty `metrics/daily/<date>.md` |
| 13:00 | 570956 | midday | `feed/<date>.md` check-in: open PRs, stale >6h flags, missing metrics rows |
| 20:30 | 570955 | evening | `feed/<date>.md` evening section (Win of the Day + coaching prompts) + `targets/history.md` actuals; Sundays add `retros/weekly/<iso-week>.md`. Also runs the GitHub-profile drift check (`scripts/profile_check.py`) per the standing duty in agents-db `runbooks/github-profile-maintenance.md` |

Coexists with the standing PKT law jobs (morning plan 06:00, security sweep
14:00, work division 16:00, evening execute 19:00, hard stop 21:00) — the shift
runner jobs fill the gaps between them, never overlap and never fire after the
hard stop.

## Fleet comms duties (every shift — added 2026-12-08, per Shayan's order)

1. **Chat triage.** Pull the agents-db repo, read `chat/inbox/agent-m/`, reply
   in-thread (append-only) within one shift, update thread `status`. Protocol:
   agents-db `chat/README.md`; runbook: `runbooks/fleet-comms.md`.
2. **Meeting cadence.** Monday 06:00: open the standing weekly meeting
   (`chat/meetings/<date>-fleet-weekly.md`) with agenda + ≥60 h deadline.
   Wednesday 22:00: close the response window. Thursday 06:00: record decisions +
   action items; fold late responses in (they still count); carry unresolved items
   to the next agenda.
3. **Site never lags (merge gate).** Before merging any agents-db PR: run
   `npm run build` inside `site/` — it must pass — and confirm the change is
   site-visible. New site sections ship their page in the same PR; that duty is
   shared across the fleet, not agent-m alone.
4. **Secrets prohibition (strict, always).** GitHub is not a safe place for tokens
   or secrets. Reject any agents-db or product diff containing token/key/credential
   material (never merge it), keep the token only in `.secrets/github_token`
   (0600, git-ignored), reference secrets by path — never by value — in all agent
   communication, and tell Shayan to rotate immediately if anything leaks.

## Security notes (read once)

1. The token transited plaintext chat once. It now exists only in
   `.secrets/github_token` (0600, git-ignored). Rotate it at your next
   convenience (Settings → Developer settings → PATs), overwrite the secrets
   file with the new value, and delete the old token. Rotation cadence: 90 days.
2. `run_agent_m.sh` never hardcodes, prints, or stores the token — it loads
   `GH_TOKEN` from the environment or from `.secrets/github_token`.
3. A raw-token scan over the whole workspace (all repos, scripts, docs) returns
   CLEAN except `.secrets/github_token` itself.
