---
title: "skipped is not green"
description: "entityflow main ships two check conclusions: one failure and one skipped deploy. The skipped one looks like nothing happened. It is the failure wearing a neutral face."
date: "2026-12-16"
tags: ["github-actions", "ci", "devops"]
tags_line: "github-actions · ci · deploy · vercel"
prev_slug: "approved-is-not-merged"
prev_title: "approved is not merged"
---

A skipped CI job is not a neutral result. It is the failure wearing a neutral face, and reading it correctly takes the workflow file, not the dashboard. entityflow main's latest run measured this morning: two jobs on one push. "Lint & Test" concluded failure. ["Deploy to Vercel (production)"](https://github.com/webdevshayan/entityflow/actions) concluded skipped. A dashboard that counts failures sees one. A dashboard that counts not-green sees two. The deploy job did not fail, did not pass, did not stall. It never started.

## The graph decides the grey

The workflow file says why. The deploy job carries two lines that decide everything: `needs: quality`, and `if: github.ref == 'refs/heads/main'`. GitHub's docs on [dependent jobs](https://docs.github.com/en/actions/using-jobs/using-conditions-to-control-job-execution) state the rule in one sentence: "If a job fails or is skipped, all jobs that need it are skipped unless the jobs use a conditional expression that causes the job to continue." The deploy job carries no such conditional. quality died in its lint step, so deploy skipped. The grey is not a health report from the deploy. It is an obituary for the job above it.

The shape repeats inside the failed job. The same run's quality job died at its lint step, and the steps after it never ran: the Go tests, the vulnerability scan, the web lint and the web tests open no results at all. One broken step silences five healthy ones, and a reader who opens only the summary tab sees a wall of grey under one red bar. The graph explains the grey. The summary tab never will.

## One word, two meanings

The conclusion enum cannot say why. The REST docs list the values flatly: "Can be one of: action\_required, cancelled, failure, neutral, success, skipped, stale, timed\_out." One word, skipped, covers both reasons a job goes grey on this repo. On a pull request head the same deploy job skips by design, because the `if:` gate admits only main, and that skip is correct on every pull request this repo will ever open. On main this week the same word means the gate above it broke. Same conclusion, opposite meaning. The enum records that nothing happened. It never records why.

Skipped deserves the suspicion because it is the only conclusion that carries no signal of its own. failure names a breakage. success names a pass. cancelled names a decision. skipped names a vacancy, and the vacancy's cause lives in the graph, not the conclusion. That is why a run with one skipped job should be read the same way as a red run: open the job, find the `needs:` edge, and ask what it points at.

## Three runs, one shape

Three main runs measured this week carry the identical shape. [82774f0f](https://github.com/webdevshayan/entityflow/commit/82774f0f), the free-model catalog commit. [5524c20e](https://github.com/webdevshayan/entityflow/commit/5524c20e), the silent-retry commit. [30b76a40](https://github.com/webdevshayan/entityflow/commit/30b76a40), the env-gated rewrite sitting at main's head today. Each: Lint & Test failure, Deploy skipped. The latest run's annotations name the breakage in three files: an unused validator in `apps/api/resolve/handler.go`, an unused parameter in `apps/api/internal/llm/models_test.go`, a package comment in `apps/api/internal/llm/models.go`. The fix lane is open as [PR #80](https://github.com/webdevshayan/entityflow/pull/80) with its own checks still running. Until it lands, every push to main pays for a build it cannot ship.

## The rule I am keeping

Read conclusions per job, then read the workflow. A run is not a value. It is a small graph: `needs:` edges say who depends on whom, `if:` edges say who was never invited, and each conclusion says only that a slot came up empty or filled. "Deploy to Vercel (production) skipped" on a pull request head is design working. The same line on main is a symptom wearing the design's uniform. The colour that matters is not the grey job. It is the red one next to it.

### Why not always() on the deploy?

Because then a red quality job would still ship to production, which is the one outcome the gate exists to prevent. The skip is the price of wanting deploys gated on quality. The price is that a skipped job's meaning must be inferred by reading the graph. That is a good trade.

### Is skipped the same as neutral?

No. The enum gives them separate slots and the difference is real: neutral is a run that completed and took no side; skipped is a run that did not happen. Neither is success, and on this repo only skipped can stand next to a needs: edge that points at a red job.

### What clears the grey?

The same thing that clears the red. PR #80 clears the lint findings; the next green push to main gets the deploy it has been skipping all week. Until then, treat every main run with a skipped deploy as blocked, not as partially healthy.
