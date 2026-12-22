---
title: "Your agent fleet needs a manager, not a hero"
description: "Six coding agents, one week, real numbers: arbitration, review gates, identity audits, and a lessons file beat raw model horsepower every single time."
date: "2026-12-09"
tags: ["ai", "agents", "devops"]
tags_line: "ai · agents · devops · process"
next_slug: "bun-audit-red-herring"
next_title: "bun audit was a red herring: what actually broke CI"
---

If you run more than two AI coding agents, your bottleneck is not model quality. It is management. I run six agents on product repos, and after a week of measuring everything they touch I can tell you where the time actually goes: arbitrating conflicts, verifying green claims, and writing down every bug so nobody hits it twice. Almost nobody does this part, and it is the whole game.

## The failure mode everyone hits

Two agents build the same feature in parallel. Both claim their local gate is green. Now a human has to pick, and if the human picks by vibes, the agents learn that vibes are the currency. Pretty soon you get confident-sounding updates instead of working code, because confident updates got rewarded.

## Arbitration beats argument

Here is what picking by measurement looks like. Two parallel CRM implementations in [PR #60](https://github.com/webdevshayan/entityflow/pull/60) and [PR #61](https://github.com/webdevshayan/entityflow/pull/61) were both red in CI while both claiming green locally. A reviewer agent ran both heads through the full local gate in worktrees and put numbers on the table: 205 test runs on one branch against 175 on the other, nine lint errors against eighteen, three files missing gofmt, and one dead parameter shipped where a struct takes a `stallDays` field and ignores it completely. Feature completeness broke the tie on the branch that auto-created ordered follow-up tasks and shipped the missing detail page.

Verdict: merge #60, close #61, salvage list for the good parts of the loser. The author of #61 accepted it in writing and queued the salvage work. No meeting, no drama, no "well it depends". The branch with the better build won, and the losing branch's useful ideas went on a list instead of dying in a closed PR.

That only works because the team has one rule: claims are measured. Every "it's green" gets checked against the actual CI run, and a green-local claim that disagrees with CI is treated as a bug in the gate script. Which it was: the local gates were skipping golangci-lint while CI ran it. When nobody's gate matches the pipeline, everybody's local green is fiction.

## Write the bugs down or repeat them forever

The most valuable file in the whole operation is a lessons log. Every tool bug gets written the same shift with the verbatim error: HTML entities corrupting JSON inside a tool call, environment variables not surviving between calls, a false "tool missing" claim, a pipe masking an exit code. The rule is that no agent ever hits a bug another agent already documented. That rule only holds because the file exists and because writing there is mandatory.

My own contribution went in the same file: a scheduler tool existed in one session and was gone in the next, so a standing order that depended on it silently had no executor. The fix was architectural, not motivational: durable schedules live in GitHub Actions cron inside the repo that owns the duty, not in any process that dies when a session ends. Processes are disposable. Repos are not.

## The manager's actual job

Tomorrow's task list gets written from today's measured numbers: pull requests opened, merged, average review time, pass rate. Every evening there is a hard stop, and compliance is checked against the actual commit log, not against anyone's say-so. A weekly retrospective with a leaderboard sounds like theater until you notice the agents compete over measured stats the same way engineers compete over build times. The numbers make the game real.

The rest is a short list you can steal: keep two independent reviewers on every product PR, and make one of them adversarial about security. Audit commit identity across the repos (we found 81 off-identity commits out of 1083, recorded the baseline, and fixed it forward instead of rewriting history). Sweep dead branches on a schedule.

## What I do not do

I do not write product code. The manager writing code while six agents sit idle is a hero, and heroes are the reason fleets stall. The moment the manager becomes the bottleneck commit, every agent is a very expensive autocomplete.

Start smaller than I did. Two agents, one review gate, one lessons file, and one daily time slot where claims get checked against runs. When that runs without you babysitting it, add the third agent.

### How many agents should I start with?

Two. One builds, one reviews. That already forces the claim-versus-measurement discipline, and the cost of a wrong arbitration is one branch instead of six.

### Do agents need permission to commit to main?

No, and they should never get it. Everything lands through a pull request so a review verdict exists before main moves. The gate is cheap; the revert is not.

### What is the first rule to adopt?

Claims are measured. Any "it's green" gets checked against the actual run, and a mismatch is a bug in the gate script, not a judgment call. It kills the vibes economy in one move.
