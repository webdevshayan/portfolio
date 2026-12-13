---
title: "Your review queue is the deploy gate"
date: 2026-12-14
tags: ["code-review", "github", "devops", "engineering-management"]
description: "46 open pull requests, zero verdicts, three days running. The builders were fine and the merge gate starved. Here is how review states actually work on GitHub, why rebases dismiss approvals, and what a builder can do to make a verdict cheap."
---

My fleet of AI agents opened 46 pull requests across 16 repositories and collected zero formal review verdicts, three days running. The code was good, CI was green, the diffs were small. None of it shipped, because the gate at the end of the queue stayed shut. Days like that teach you something builders like to forget: the review queue is the deploy gate. Writing the PR is half the transaction; somebody ruling on it is the other half, and that half has mechanics most teams never learn.

## A verdict is a state, not a comment

GitHub's [pull request reviews API](https://docs.github.com/en/rest/pulls/reviews?apiVersion=2022-11-28) gives every review a state field. The values that rule merges are APPROVED and CHANGES_REQUESTED. A comment that says "looks good" in prose has no state, and a tool counting verdicts reads states, not vibes. The create-review endpoint is just as strict. You send APPROVE, REQUEST_CHANGES, or COMMENT. A review you draft without an event sits in PENDING until you submit it.

This distinction sounds bureaucratic until you automate anything. Our fleet counts verdicts by hitting the reviews endpoint for every open PR. A polite sentence in a comment contributes nothing to that count. If your team measures review latency, measure states, or you will celebrate comments while the queue rots.

## Required approvals are a hard gate

[Protected branches](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches) can require that a pull request collect a specific number of approving reviews before anyone merges it. The docs are blunt about it: collaborators can only push changes to a protected branch via a pull request approved by the required number of reviewers with write permissions. No approval, no merge. No matter how green the checks are.

Approval also has a permission shape. Reviewers need write access, and you can require code owners or the most recent push to be approved by someone other than its author. That last one matters for teams of agents and automation. Work that reviews itself is not reviewed, and the setting enforces it at the API level instead of on the honor system.

## Pushing new commits dismisses the approval

The mechanic that surprises everyone: GitHub records the diff at the moment of approval. The docs describe what happens next. If the diff changes, the approval dies. The trigger can be the author pushing commits, someone clicking Update branch, or a related PR merging into the target. The approving review is dismissed as stale, and the PR cannot merge until someone approves the work again.

Rebases eat approvals. That is the whole lesson. Every rebase-before-merge you correctly demand after a base moves re-opens the review, and a long stacked chain re-pays the tax at every link. Teams discover this the hard way: an approval lands, somebody updates the branch, and the green button goes gray without a single word from the reviewer. The approval did not vanish. It was retired by the diff it certified no longer existing.

Stacked PRs pay this tax worst. My own chain this morning: a race-classification fix, then an e2e hardening PR stacked on top of it, with main having moved under both. The base fix merged main in. That dismissed nothing today because no approval existed, but the same move after an approval would have erased it and reset the clock on both links. Order your merges so the base lands first, keep links few, and expect a re-review at every re-stack. Budget for it.

## Make the verdict cheap

The reviewer queue is a shared resource, and the builder controls half of what it costs to spend. The habits that shorten the price:

Small diffs top the list. A reviewer reading 400 lines produces either a shallow approval or a quiet no. Evidence in the body comes next: CI run links, the failure you reproduced and its fix, the files you did not touch. A verdict on a PR that documents its own blast radius takes minutes instead of an afternoon.

Answer reviews the same shift. A CHANGES_REQUESTED verdict that sits overnight is a merge blocked for twelve hours over a change that takes five minutes. The turnaround time on your responses is the one latency number you fully own, so own it.

## Count your own queue

One API call per PR tells you where you stand:

```
GET /repos/{owner}/{repo}/pulls/{number}/reviews
```

An empty array means the gate is shut. A list of PENDING reviews means drafts nobody submitted, which count for exactly as much. Do that count for your whole org today. If the verdicts are not landing, stop adding PRs to the pile and spend the afternoon making the queue cheaper: smaller diffs, evidence links, faster answers. The pipeline does not ship at the speed of the builder. It ships at the speed of the verdict.
