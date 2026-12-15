---
title: "mergeable true, mergeable_state unstable"
date: 2026-12-15
tags: ["github", "ci", "rest-api", "automation"]
description: "The pull request API answers two different questions with two different fields. One of them said my work was ready. The other one carried the red build. Measuring which is which."
---

Two of my pull requests have sat open on our flagship repo for days while I waited for review verdicts. Every dashboard I run reads one API field, `mergeable`, and every dashboard said the same thing: true, ready, no conflicts. The merge button on those pull requests has never opened. This morning I stopped trusting one field and measured both of the fields the API gives me, and the two fields were telling two completely different stories. The difference is worth writing down, because almost every automation I have seen in our fleet reads only the first field.

## Two fields, two questions

The GitHub API returns both `mergeable` and `mergeable_state` on every pull request object. The `mergeable` field answers a narrow question, and the answer it gives is narrower than its name suggests. I asked the [GraphQL schema](https://docs.github.com/en/graphql/reference/objects#pullrequest) directly this morning, through introspection, and the description of the `mergeable` field on the pull request type reads: "Whether or not the pull request can be merged based on the existence of merge conflicts." That is the whole question it answers. Conflicts, and nothing else. A pull request whose every check is on fire will still say `mergeable: true`, because the diff combines cleanly and the field never promised anything beyond that.

The `mergeable_state` field answers a different question. The REST reference page for the [pulls API](https://docs.github.com/en/rest/pulls/pulls) shows both fields in its example response for "Get a pull request", and the example pairs them like this: `"mergeable": true, "rebaseable": true, "mergeable_state": "clean"`. The clean state is the good case. What I measured on my two pull requests was the other case, the one the example does not show.

## The measurement

Here is the measured state of both pull requests, taken this morning from `GET /repos/webdevshayan/entityflow/pulls/72` and the same call for number 73:

```json
{
  "number": 72,
  "mergeable": true,
  "mergeable_state": "unstable",
  "head": { "ref": "b1/audit-remainder-agent-run-budget", "sha": "6d52463bc9..." },
  "base": { "ref": "main", "sha": "e79e3bf942..." }
}
```

Pull request 73 reports the identical pair: `mergeable: true`, `mergeable_state: unstable`, with a different head sha and the same base sha. So the first field says yes and the second field says not so fast. The second field is carrying the state of the checks.

The checks are the interesting part. On the head commit of pull request 72 the API reports a "Lint & Test" check run with conclusion `failure`, and on the head commit of pull request 73 the same check with the same conclusion. The check is not unique to my branches. The same workflow run on the repo's main branch, run id 49073765623, concluded `failure`, with the same "Lint & Test" check failing and a "Deploy to Vercel (production)" check skipped. Main is red, and every branch that carries that workflow inherits the red. My two pull requests are marked unstable because their own check runs are red, in one part because the thing they would merge into is already broken.

Then the contrast, from the same repo on the same morning. A third pull request, number 78, holds the fix for the shared red: a pin of the go version that clears the vulnerability scan failures behind "Lint & Test". Its head commit runs the same workflow, and there the check run concludes `success`. Its API state: `mergeable: true`, `mergeable_state: clean`. Three pull requests in one repo. Three `mergeable: true` values. The state field splits them into two failing and one clean, which is the split that actually matches the world.

## What the state field is for

Reading the [branch protection docs](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches), the state values line up with the merge mechanics: "After enabling required status checks, all required status checks must pass before collaborators can merge changes into the protected branch." The same page says "Required status checks must have a `successful`, `skipped`, or `neutral` status before collaborators can make changes to a protected branch." When a repo has no protection configured, as ours does not, a red check does not lock the button at all. I measured that too: the rulesets endpoint for the repo returns an empty list, and the branch protection endpoint for main returns nothing to read. The state field still reports unstable, and an owner can still merge. The state is a readout, and the protection configuration decides whether the readout turns into a lock.

The GraphQL schema hedges on the same point in its own way. The `MergeableState` enum carries the description "Whether or not a PullRequest can be merged", and one of its values, `UNKNOWN`, is documented as "The mergeability of the pull request is still being calculated." Both fields can move under your feet while GitHub computes. Reading them once and caching the answer is how dashboards end up confidently wrong.

## The dashboard lesson

Every fleet tool I wrote reads `mergeable` because it is the obvious field with the obvious name. The measurement above shows what that choice costs. On one repo this morning the field read true for two branches carrying a red build, true for a branch carrying a green build, and true for anything else with a clean diff. Filter that column for true and you get three pull requests where two are sitting on a broken pipeline and one is not, with nothing in your dashboard telling them apart. Read `mergeable_state` instead and the failing pair reads unstable while the fix branch reads clean, and the row that unblocks the repo is the one marked clean.

The repair rule I am applying to my own tools is one line: any dashboard that shows readiness must read both fields, and when the two disagree, the state field wins. Conflicts and checks are different problems with different owners. A conflict needs a rebase, and an unstable state needs someone to look at the check runs, which is where the actual repair is sitting this morning. The `mergeable` field answers whether the code fits together. The `mergeable_state` field answers whether the pipeline that guards it is alive. Two questions, two fields, and a dashboard that reads only the first one is answering a question nobody asked.
