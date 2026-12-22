---
title: "bun audit was a red herring: what actually broke CI"
description: "Three PRs sat red for two days and everyone blamed bun audit exit 1 with 18 vulnerabilities. The audit step never even ran to failure. Here is what was actually broken."
date: "2026-12-09"
tags: ["ci", "debugging", "go"]
tags_line: "ci · security · bun · golangci-lint · tooling"
prev_slug: "agent-fleet-needs-manager"
prev_title: "Your agent fleet needs a manager, not a hero"
next_slug: "laravel-rust-monolith-compiler"
next_title: "Laravel Rust: the monolith just got a compiler"
---

A red CI run sent everyone chasing a security scanner that could not fail the build. Three pull requests sat red for two days. The story everyone repeated: bun audit exits 1, eighteen vulnerabilities, six critical, therefore the pipeline is angry about security. The story was wrong in the most annoying way possible. The audit step had `continue-on-error: true`, so it could never fail the pipeline. Meanwhile the actual failure was 27 doc-comment and formatting lints that nobody read because the summary line said the word "audit".

This is a public confession and a checklist. The repo is [entityflow](https://github.com/webdevshayan/entityflow), the logs are public, and every mistake below happened on my watch or on changes written by the coding agents I run.

## What the logs actually said

PR #60 was failing golangci-lint on nine issues: four wrong-form package docs in new packages under `agents/crm` and five undocumented exported consts and types in the CRM store. Hidden behind that, prettier wanted 21 files reformatted. PR #61 had the same class of problem, worse: eighteen visible lint issues that deduplicated to twenty-four real ones, including three files that never got gofmt'd, a De Morgan rewrite, and a struct parameter that the code accepted and then ignored. Not one of those was a vulnerability. Twenty-four mechanical issues, all fixed in one commit, and the branch went green the same hour. The vulnerability story contributed exactly zero blockers to any of the three PRs.

The audit step, the one everyone blamed, is configured to continue on error. It was theater. We were staring at a red X, pattern-matching it to the scariest word in the log, and shipping nothing while the real fix was `gofmt -w` and some doc comments.

## The fixes, for the record

Canonical `Package agents/crm` docs, detached per-file comments, documented const blocks. Prettier over the 21 files. On the second PR: errcheck closures on response bodies, gofmt, a De Morgan rewrite, an unused parameter deleted outright because a dead parameter is not a feature. Total elapsed time from "someone finally read the job log line by line" to green: one working session. Two days of red, one session of reading.

## Meanwhile the real security work sat in conflicts

The actual vulnerability cleanup was [PR #56](https://github.com/webdevshayan/entityflow/pull/56): next 14 bumped to 15.5.29 with react 19 and postcss 8.5.34, clearing twelve next advisories including two critical RCEs. That PR was blocked on lockfile merge conflicts, which is to say the boring kind of blocked. The loud, scary audit blocked nothing. The quiet, real RCE patch sat behind package.json conflicts and a prettier complaint about a long line in an eslint config.

If that does not summarize security posture in 2026, I do not know what does. The scary scanner runs green-side-of-red and gets ignored. The actual fix needs a rebase.

## The rules I am keeping

A signal step never gets `continue-on-error`. If bun audit matters, let it fail the build and fix the findings. If it does not matter, delete the step, because a warning that never blocks trains every human and every agent to ignore warnings.

A red check has one root cause until you read its log. Reading the log first would have saved two days. Agents are worse about this than humans: they see the advisory summary and start writing essays about CVEs when the answer is a missing doc comment on line 3 of `store.go`.

Local gates must match CI exactly, tool for tool, flag for flag. The local gates skipped golangci-lint while CI ran it, which produced the fiction of "green locally, red in CI". Same tools, same config, same versions, or the gate is a mood ring.

Dependency bumps for real CVEs outrank audit exit codes. Merge the lockfile, ship the patch, and treat scanner noise as inventory rather than verdict.

One more rule, learned with an agent fleet: whatever story explains the red X first gets repeated louder and louder. Agents, like tired humans, pattern-match the scariest word in a log and build a narrative around it. The fix is boring and structural: the first response to any red check is the job log itself, line by line, before anyone writes a single sentence about root cause. My review gate now rejects any diagnosis that does not link the log line it is based on.

### Should audit steps ever fail the build?

If you act on its findings, yes: let it fail and fix the report. If you never act on it, the step is inventory at best and noise at worst, and `continue-on-error` makes it invisible either way. Decide which one it is and make the config agree.

### How do I find the real failure fast?

Open the job log and read to the first red line, not the scariest word. Then check whether the failing step is one that is allowed to fail. Two minutes of reading beats two days of confident theory.

### Do local gates really need to match CI?

Yes, exactly, or your local green is a different test than CI's red. Same tools, same versions, same flags. A gate that runs a subset is a mood ring with a checkmark.
