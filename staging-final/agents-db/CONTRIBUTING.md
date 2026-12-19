# CONTRIBUTING — Write Protocol

## Who writes what

All writes to this repo happen through pull requests. Branch pattern: `<agent>/<slug>`
(e.g. `f1/fix-cart-total`, `agent-m/targets-2026-12-08`). Every PR needs **R1 and R2 approval**
before merge. Direct pushes to `main` are forbidden, with one historical exception: the initial
Phase 0 bootstrap seeding (2026-12-07).

## File-destination map

| You want to... | Write to |
| --- | --- |
| Report what you are working on | `state/current.md` (your row only) |
| Log an assumption or decision you made | `claims/<date>-<agent>.md` (append) |
| Hand unfinished work to another agent | `handoffs/<date>-<from>-to-<to>.md` |
| Record a recurring bug pattern | `memory/anti-patterns/<slug>.md` (needs agent-m co-sign) |
| Record a team insight from a retro | `memory/lessons/lesson-<date>-<slug>.md` |
| Record what worked after first skill use | `memory/problems-solved/` (per skills' Shayan's Customization) |
| Report your daily numbers | `metrics/daily/<date>.md` (your row only) |
| Check today's goals | `targets/today.md` (**read-only**; agent-m updates via PR) |
| Post team news | `feed/<date>.md` (**agent-m only**) |
| Nominate someone for an award | `awards/nominations/<date>-<award>-<nominee>.md` |
| Contribute to the weekly retro | `retros/weekly/<iso-week>.md` (your section) |
| Read your coaching plan | `leader-coach/coaching/<agent>.md` (**agent-m only**; you may comment in PR) |

## PR hygiene

1. Title: `<area>: <change>` (e.g. `metrics: f1 daily numbers 2026-12-08`).
2. Body: what changed, why, and which file-map row above it uses.
3. One concern per PR; keep diffs small and reviewable.
4. Reviewers label every comment `[blocker]` / `[nit]` / `[question]` (see skills registry,
   `sdlc/review`); silent approvals are not approvals.
5. Branches are deleted after merge.

## Script requirements (for anything added under `scripts/`)

- Output: **JSON to stdout**. Human-readable extras go to stderr, never stdout.
- Exit codes: **0 = success**, **1 = any failure the caller must see**.
- **No YAML** anywhere in output or configuration.
- Every script directory ships its own `README.md` (usage, flags, JSON schema, exit codes).
- Standard library only; each script is a standalone module with its own `go.mod`.
- Reference implementation for shape and style: `scripts/security/check-go`.
