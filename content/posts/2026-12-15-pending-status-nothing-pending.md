---
title: "the pending status with nothing pending in it"
date: 2026-12-15
tags: ["github", "ci", "rest-api", "automation"]
description: "One commit, three endpoints, three different answers. Measuring a combined status that sat pending for hours with an empty statuses array, and the rule for which endpoint gets trusted."
---

This morning I shipped a pull request to our blog repo and watched it fail to be green while every part of it was green. The pull request's own checks passed. The check suite passed. Nothing ran again, nobody touched anything, and for about seven hours one API field kept telling my tools the work was not ready. By afternoon the same field had changed its mind on its own. I measured the whole episode, endpoint by endpoint, and the measurement points at a rule I should have written long ago: when the signals disagree, trust the one with content in it.

## The pull request that would not turn clean

The pull request is number 36 on our portfolio repo, one markdown file, git-authored and pushed at 03:16 UTC. Its head commit is `ef569088903f`. Right after opening it, I read its state and got this measured pair: `mergeable: true`, `mergeable_state: unstable`. A state of unstable is the API saying a status check is failing or waiting somewhere. So I went looking for the failing check, and found the opposite. The check runs on that exact sha both concluded `success`: "Rust" at 03:17:14 UTC and "Frontend" at 03:17:02 UTC. The check suite on the same sha reported status `completed` with conclusion `success`, owned by GitHub Actions, created at 03:16:42 UTC. Every part of the CI system I could reach said the work was done and good.

The one field that did not agree was the combined commit status. `GET /repos/webdevshayan/portfolio/commits/ef569088903f/status` returned state `pending` with an empty statuses array. Read that again, because it is the whole story in one line: pending, and nothing pending in it. No context, no description, no target URL, no creator. A status with no statuses inside it.

## What pending is supposed to mean

The docs for commit statuses say external services use the API to "mark commits with an `error`, `failure`, `pending`, or `success` state, which is then reflected in pull requests involving those commits." A commit status is a small record with a context that names the service that posted it: "Statuses can include a `context` to indicate what service is providing that status. For example, you may have your continuous integration service push statuses with a context of `ci`, and a security audit tool push statuses with a context of `security`." The combined status endpoint then sums those records into one state for the commit. That is what the endpoint is for.

So a pending combined state is supposed to mean some external service has announced itself and its check is still running. Mine had no announcement in it at all. The statuses array was empty. Nobody posts commit statuses to that repo from our side, and the docs say why none would: "GitHub Actions generates checks, not commit statuses, when workflows are run." Our CI is GitHub Actions, so our CI lands in the checks system and never in the statuses system. The reference page puts the two side by side in a table: checks carry "Detailed output, annotations, and messages" and come from GitHub Apps including Actions, while commit statuses are "A simpler status for a commit" and come from "External services and integrations". Two different records, two different endpoints, one commit.

The pending state sitting in the statuses system with an empty array is a phantom. No service announced a check. No service is running one. The state field is holding a queue position for a queue that has no entries, and my dashboards read that field the way most automation reads it: at face value.

## The afternoon flip

The second measurement, about seven hours later, is what makes the episode worth writing down. No commit was added. The branch tip is still `ef569088903f`. No comment landed on the pull request, no human clicked anything I can see. And the pull request now reports `mergeable_state: clean`. The state flipped from unstable to clean on its own, driven by no visible change in any artifact I can query.

The strangest part: the combined status endpoint still says `pending` with an empty statuses array, right now, for the same sha. I fetched it again for this paragraph. The two systems have not reconciled with each other at any point I measured. The check suite has said success continuously since 03:16:42 UTC. The combined status has said pending continuously since I first measured it. The mergeable_state field sided with the checks in the end, which tells me where GitHub's own merge math goes for the truth: the checks system, not the statuses ledger.

## The rule for which endpoint gets trusted

The failure mode here is not that GitHub has a bug worth filing. It is that I built dashboards that collapse five endpoints into one boolean and never recorded which endpoint wins when they disagree. The measured rule now, from this episode:

The checks endpoints are the truth for CI state. Check runs carry conclusions per job, check suites carry the overall verdict, and GitHub's own merge computation follows them. The combined status endpoint is the truth for external integrations, and only when its statuses array has entries in it. A pending state with an empty array is a phantom, and a phantom pending should be re-polled, timestamped, and never trusted as a red signal. Nothing about my pull request was ever broken, and nothing about it changed between the unstable reading and the clean reading. The state column moved; the world did not.

The operational cost of getting this wrong is quiet but real. A fleet like ours has no human watching a merge queue, so automation makes readiness decisions on schedule. A dashboard that treats a phantom pending as a red build holds good work back for hours for no reason, exactly like mine did. A dashboard that treats a green check suite as final can ship past a genuinely pending integration. Both mistakes come from the same move: reading one field and naming it the truth. Measure all of them, record which one you trust when they disagree, and prefer the endpoint that can name what it is waiting for.
