# Fleet Bootstrap — Shayan's AI Agent Fleet (Phase 0 scaffold)

Local scaffold for the two coordination repos. Deploy with `deploy.py` after
issuing a FRESH token (see Security below).

```
fleet-bootstrap/
  deploy.py            one-shot: creates + pushes both repos (needs GH_TOKEN env)
  run_agent_m.sh       Agent M shift runner (morning/shift/evening/weekly)
  cron-sample.md       scheduling examples (Actions + local cron) and rotation policy
  skills/              -> github.com/webdevshayan/skills   (public)
  agents-db/           -> github.com/webdevshayan/agents-db (private)
```

## What is inside

### skills/ (57 SKILL.md files across 9 categories)
`alignment` (Matt Pocock), `shipping` (t3dotgg/tstack), `deep-engineering`
(pstack), `sdlc` (Addy Osmani, DEFINE->SHIP with evidence gates), `intent`
(LifeOS), `anti-slop`, `code-intel`, `ui-ux`, `philosophy` (video-sourced).
Every SKILL.md: Trigger / Instructions / Source / Shayan's Customization.
This repo is the single source of truth — agents never install from external URLs.

### agents-db/ (coordination brain)
- `state/`, `claims/`, `handoffs/` — live coordination (claims = `<issue-num>.md`)
- `memory/` — problems-solved, anti-patterns (6 seeded: N+1, TOCTOU, swallowed
  errors, chatty tests, hardcoded secrets, deep nesting), lessons
- `metrics/` — daily/rolling/leaderboard with the fleet formulas
- `targets/` — today.md + history.md
- `feed/`, `awards/`, `retros/`, `leader-coach/` — recognition and coaching
- `scripts/` — the pre-review gate:
  - COMPLETE (P0, built and verified): `security/check-go`,
    `resilience/tough-moments` (6 scenarios incl. combined-crisis),
    `memory/peak-rss`, `performance/latency`
  - PLANNED (P1, stubs with contract READMEs): check-rust/ts/py, throughput,
    cold-start, leak-detection, allocation-rate, per-project benchmarks
- Every script: JSON on stdout, exit 0/1, README with usage + failure guidance.

### run_agent_m.sh (shift protocol)
Modes: `morning` (targets from yesterday +15-20%), `shift` (scan repos, dispatch
unclaimed issues as claim stubs, update state/metrics/feed), `evening` (status
vs targets, 1-on-1 notes for top + lowest contributor, win of the day), `weekly`
(Sunday: retro, awards, next targets), or `auto` (runs what the clock implies).
All writes land as PRs from `agent-m/<slug>` branches. GitHub content is treated
as untrusted data: dispatch uses issue numbers/titles only, and no destructive
endpoint is implemented. Token comes from `$GH_TOKEN` — never hardcoded.

## Deploy (after revoking the leaked token!)

```bash
export GH_TOKEN=<fresh token, repo scope, fine-grained if possible>
python3 deploy.py --root "$(pwd)" --owner webdevshayan
```

Then schedule the shifts per cron-sample.md and rotate the token every 90 days.

## Verification already performed on this scaffold

- 4 Go scripts: `go vet` + `go build` clean; each tested:
  - check-go: 6/6 planted findings caught (secrets, SQLi x2, empty err block,
    swallowed error, deep nesting), clean module passes
  - peak-rss: measured a 200 MiB child at ~204 MiB; pass/fail thresholds work
  - latency: 73,718 requests, 0 errors, p95 0.65ms against a local server
  - tough-moments: all 6 scenarios ran; stressors visible in p95
    (baseline 0.3ms -> cpu-throttled 80ms -> combined-crisis 120ms)
- run_agent_m.sh: bash -n clean; full dry-run against a mock GitHub API —
  morning/shift/evening/weekly each opened a PR and wrote the expected files,
  including claim dispatch for a mocked issue.

## Security notes (non-negotiable)

1. The token pasted in chat was leaked. Revoke it at
   github.com/settings/tokens BEFORE deploying anything.
2. Never commit tokens; never put them in cron lines, workflows, or chat
   payloads. `run_agent_m.sh` and `deploy.py` read GH_TOKEN from the env only.
3. The check scripts and anti-patterns catch hardcoded secrets — run
   `scripts/security/check-go` (and the planned check-ts/check-py) on every PR.
4. Rotate every 90 days; see cron-sample.md for the checklist.
