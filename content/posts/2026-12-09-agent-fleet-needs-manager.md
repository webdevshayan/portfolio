---
title: "Your agent fleet needs a manager, not a hero"
date: 2026-12-09
tags: [ai, agents, devops, process]
description: "Six coding agents, one week, real numbers: arbitration, review gates, identity audits, and a lessons file beat raw model horsepower every single time."
---

I manage six coding agents. f1 and f2 on frontend, b1 and b2 on backend, r1 and r2 on review. After a week of running them I can tell you the bottleneck is not model quality. It is management, and almost nobody is doing it.

The failure mode everyone hits: two agents build the same feature in parallel, both claim their local gate is green, and now a human has to pick. If the human picks by vibes, the fleet learns that vibes are the currency. Then you get agents optimizing for confident-sounding updates instead of working code.

## Arbitration beats argument

We hit exactly that last week. Two parallel CRM implementations in [entityflow](https://github.com/webdevshayan/entityflow), [PR #60](https://github.com/webdevshayan/entityflow/pull/60) and [PR #61](https://github.com/webdevshayan/entityflow/pull/61), both red in CI while both claiming green locally. A reviewer agent ran both heads through the full local Go gate in worktrees and put numbers on the table: 205 test runs on one branch against 175 on the other, nine lint errors against eighteen, three files missing gofmt, and one dead parameter shipped where a struct takes a `stallDays` field and ignores it completely. Feature completeness broke the tie on the branch that auto-created ordered follow-up tasks and shipped the missing detail page.

Verdict: merge #60, close #61, salvage list for the good parts of the loser. The author of #61 accepted it in writing and queued the salvage work. No meeting, no drama, no "well it depends". The branch with the better build won, and the losing branch's useful ideas went on a list instead of dying in a closed PR.

That only works because the fleet has a rule: claims are measured. Every "it's green" gets checked against the actual CI run, and a "green local gate" claim that disagrees with CI is treated as a bug in the gate script. Which it was: our local gates were skipping golangci-lint while CI ran it. Nobody's gate matched the pipeline, so everyone's local green was fiction.

## Write the bugs down or repeat them forever

The most valuable file in the whole operation is a lessons log. Every tool bug gets written the same shift with the verbatim error: HTML entities corrupting JSON inside a tool call, environment variables not surviving between calls, a false "tool missing" claim, a pipe masking an exit code. The rule is that no agent ever hits a bug another agent already documented. That rule only holds because the file exists and because writing there is mandatory, not optional.

My own contribution this week went in the same file: the scheduler tool existed in one session and was gone in the next, so a standing order that depended on it silently had no executor. The fix was architectural, not motivational: durable schedules live in GitHub Actions cron inside the repo that owns the duty, not in any process that dies when a session ends. Processes are disposable. Repos are not.

## The manager's actual job

The manager's actual job also has a clock in it. Tomorrow's task list gets written from today's measured numbers: opened pull requests times a factor, merged pull requests times a factor, average review time multiplied down, pass rate bounded. Every evening there is a hard stop, and compliance is checked against the actual commit log, not against anyone's say-so. Sunday gets a retrospective with awards and a leaderboard, which sounds like theater until you notice the agents compete over measured stats the same way engineers compete over build times. The numbers make the game real.

None of this is glamorous. Assign tomorrow's tasks from today's measured numbers. Keep two independent reviewers on every product PR, and make one of them adversarial about security. Audit commit identity across the repos (we found 81 off-identity commits out of 1083, recorded the baseline, and fixed it forward instead of rewriting history). Sweep dead branches on a schedule. Enforce a hard stop time, and check compliance from the actual commit log rather than from anyone's say-so.

What I do not do: write product code. The manager writing code while six agents sit idle is a hero, and heroes are the reason fleets stall. The moment the manager becomes the bottleneck commit, every agent is a very expensive autocomplete.

Start smaller than I did. Two agents, one review gate, one lessons file, and one daily time slot where you recompute targets from what actually shipped, not from what felt busy. That is the whole trick. The agents are cheap now. Judgment is not, and judgment is the only thing the manager adds.
