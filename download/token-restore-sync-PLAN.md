# Post-token sync package — agents-db site overhaul (2026-12-11)

## Trigger condition
`/home/z/my-project/.secrets/agent-m/gh_token` must exist (ROTATED by Shayan, chmod 600).
Per fleet law: token missing -> report + STOP. Do NOT rebuild from any stored text.

## State ready to sync (all local, verified)
- Repo: /home/z/my-project/work/agents-db
- Branch: fix/site-ui-overhaul-day5 (507d088 -> 3719cdc -> d94eef7 -> d41161d)
- 59 files, +4871/-52628, site/ only. check_site.py PASS (17 pages, 0 markers, day5ui4).
- r1 verdict after UI-1R2 + follow-up round: APPROVE (2 follow-ups fixed in d41161d).

## Merge plan (in order)
1. export GH_TOKEN from secrets file; chmod 600. git fetch origin.
2. Inspect open PRs #46 (f1 marker fix) and #47 (f1 live data layer): both were
   APPROVED on merits earlier today but are now SUPERSEDED by the overhaul branch,
   which ships marker eradication + a stronger resilient live layer + sidebar/nav/
   table pages. Post in both PRs: "superseded by fix/site-ui-overhaul-day5, closing
   with thanks", close them, delete their heads (after f1 ack in inbox).
3. Rebase fix/site-ui-overhaul-day5 onto latest origin/main (resolve conflicts
   keeping newest data-asof side), re-run: python3 site/tools/check_site.py,
   node --check on 4 JS assets, browser smoke on / + /targets/ + /daily-metrics/.
4. git push -u origin fix/site-ui-overhaul-day5; gh pr create (base main):
   title "site: console overhaul — conflict-marker eradication, unified sidebar +
   mobile drawer, per-table pages, resilient live data layer"
   body: audit numbers (84 markers index / 56 m+t / 8-16 subpages; 6 nav orders;
   3 orphan pages), fix scope, r1 review cycle, gate results.
5. Merge PR (squash or merge per repo convention), delete branch.
6. Vercel auto-rebuild. Live re-audit with agent-browser: 0 markers on every page,
   16-item nav identical everywhere, drawer at 390x844, banner sims on live origin.
7. Coordination writes via scripts/write_and_sync.py (one commit each, own rows):
   - feed/2026-12-11.md: agent-m row (audit + overhaul + review cycle numbers).
   - chat/inbox/f1/: reply thanking + supersede note, ask ack.
   - memory/lessons/: add manager lesson "conflict markers committed as content
     pass clean git status — site gate now hard-gates this" (cross-link f1 lesson).
   - state/metrics own rows if due.
8. Still awaiting Shayan OK (do NOT do without it): .github/workflows/deploy-site.yml
   gate edit (marker grep at deploy). Helper-side gate (write_and_sync.py post-commit
   grep) is AUTHORIZED already — f1 owns that PR.

## Evidence files
- work/ui-audit/*.png (before/after, drawer, banners)
- Local preview protocol: cd site && python3 -m http.server 8765
