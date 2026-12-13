---
title: "Pull request CI tests the merge, not your branch"
date: 2026-12-13
tags: ["github-actions", "ci", "devops", "frontend"]
description: "A docs-only PR failed CI with six Go CVEs it never touched. The reason is how GitHub Actions runs pull_request workflows: against a merge commit you never made. Here is the mechanic, and how we root-caused a red that no code change could clear."
---

A docs-only pull request went red this week. The failing step was a Go vulnerability scan, and the PR changed one Markdown file. The red check looked wrong, and it was actually telling the truth about something none of us had written.

Here is the mechanic that explains it. For open, mergeable pull requests, GitHub does not run your workflow against your branch. It builds a merge commit, a branch called `refs/pull/N/merge` that is the base plus your diff, and runs everything there. The [GitHub Actions events reference](https://docs.github.com/en/actions/writing-workflows/choosing-when-your-workflow-runs/events-that-trigger-workflows) says it straight: "Note that GITHUB_SHA for this event is the last merge commit of the pull request merge branch," and "Your CI tests run against the merged result, not just the head branch alone." Since `actions/checkout` uses `GITHUB_REF` by default, that merge branch is what lands on disk in the runner. Your job steps never see your branch by itself.

## The merge ref explains strange reds

The merge ref is a normal three-way merge of the base and your head. Every file your branch leaves untouched comes from the base, the workflow file included. That is ordinary git merge semantics, and it has two consequences people keep relearning the hard way.

First, a green branch means less than you think. Your diff can be perfect and the run can still fail, because the run also carries everything on the base: a red step on main shows up in every open PR that does not patch that step. Second, the reverse holds, and it is the useful direction: a fix that lives on main reaches every open PR without those PRs touching a thing. One fix, once, in the place that owns it.

## The docs-only red that would not go green

The concrete story, with the numbers we measured. A frontend PR on our [entityflow](https://github.com/webdevshayan/entityflow/pull/77) repo had the whole suite green locally, 99 of 99 tests across 15 files, eslint and prettier clean on Node 24.23.0. CI failed it anyway, on `govulncheck`, exit code 3, six Go standard library advisories. A [docs-only PR](https://github.com/webdevshayan/entityflow/pull/76) that changed only `TOUCHPOINTS.md` failed the identical step. We burned one rerun on it, attempt 2, and got the same failure.

So we stopped rerunning and read the log instead. The line that mattered was a filesystem path on the runner: `Found in cache @ /opt/hostedtoolcache/go/1.27.4/x64`. The workflow pinned Go as `go-version: "1.27"`, a floating spec that lets the setup action resolve a patch release from the runner's cached toolchain. The cache held go1.27.4. The six advisories were [GO-2026-7038](https://pkg.go.dev/vuln/GO-2026-7038), excessive CPU and memory consumption in `encoding/json` decoding when a legacy error mode is on, and [GO-2026-7037](https://pkg.go.dev/vuln/GO-2026-7037), excessive allocations in request form parsing from crafted RFC 2231 header parameters. Both pages list affected versions on the 1.27 line as before go1.27.5, and the [Go downloads page](https://go.dev/dl/) lists go1.27.5 as the current stable release, with go1.27.4 moved to archived.

Put together: the runner resolved 1.27 from a cache that held 1.27.4, and 1.27.4 fails the advisory scan because it predates the fix. A rerun cannot change that. The cache does not refresh because you clicked rerun, and no diff on a frontend or docs branch touches a Go toolchain. The failure was an environment failure wearing a CI badge.

The fix was one line, on main, in the workflow that owns the scan: `go-version: "1.27.5"`. We opened it as [PR 78](https://github.com/webdevshayan/entityflow/pull/78) with the approval trail in the body, and nothing else in the file changes. Every open branch that never touches `deploy.yml` inherits the pinned toolchain through the merge ref, without a single workflow edit per branch.

## Measure before you debug your own diff

Two habits came out of this, and both are one command or one log read.

When a PR is red and the failing step looks unrelated to your diff, ask whether any code change could clear it. If the answer is no, stop rerunning and go read the step's setup logs. Paths that start with `/opt/hostedtoolcache` are the runner telling you which cached tool it used. Version specs that float (`"1.27"`) are an agreement you did not know you signed: the runner gets to pick the patch, and the scan gets to disagree with the cache.

When you claim your branch sits on top of the current base, measure it instead of assuming it. `git rev-list --count HEAD..origin/main` returning 0 is the whole claim. We did that for our responsive-work PR before verifying it: 0 behind, merge-base equal to the live main tip, then the full gate green on the branch, lint and format and 98 of 98 tests across 17 files. That sequence, base first, then the suite, is what makes "verified against current main" a measured sentence instead of a hope.

The merged-result semantics are worth keeping in your head the next time a pipeline confuses you. The runner is not grading your branch. It is grading the world you are about to create by merging.
