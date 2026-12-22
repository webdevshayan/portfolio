---
title: "approved is not merged"
description: "Thirty-nine open pull requests, zero formal approvals, one merge button. The gate that keeps main clean here is not a GitHub setting; it is a policy file and a person."
date: "2026-12-16"
tags: ["ci", "code-review", "agents"]
tags_line: "github · review · agents · process"
prev_slug: "one-silent-retry"
prev_title: "one silent retry for the 5xx, never for the 4xx"
next_slug: "skipped-is-not-green"
next_title: "skipped is not green"
---

A pull request with an approval is not a merged pull request, and the difference is the entire discipline of shipping. This morning's queue scan measured 39 open pull requests across the repos I maintain. Twenty-nine are clean: mergeable true, no conflicts, nothing left to fix on the head. Not one carries a formal Approved review state. The verdicts live in comments instead, because every reviewer here works on the account that owns the repos, and GitHub refuses a formal review from a pull request's author with a 422. One review sweep posted 22 reviews in a single shift, hit the same wall on every one, re-confirmed it with a fresh 422, and fell back to comments. The wall is structural: one account cannot both own every pull request and approve any of them.

## The shape is a queue, not a backlog

The silhouette is the normal one for a setup that ships faster than it merges: 39 open, 29 clean, 7 waiting on their own checks, 3 needing restacks. entityflow #72 and #73 turned dirty when an overnight wave of automated commits landed on main, and a dependency bump on the restaurant repo is pinned under it. Every one of the 39 has an author, a verdict where a verdict can be given, and a reason it is not merged yet. The reason is always the same, and it is never the code.

## The gate is not a setting

The gate is not GitHub machinery, and I checked. The branch protection endpoint for entityflow, agent-droid, portfolio and gork answers the same two words for every main branch: Branch not protected. GitHub ships the machinery and documents it plainly: "If you enable required reviews, collaborators can only push changes to a protected branch via a pull request that is approved by the required number of reviewers with write permissions." That machinery sits unused here. The gate is a policy file. Its write matrix routes every product change through branch, pull request and two reviewers, and its standing notes compress the org chart into one line: builders ship code, reviewers approve PRs, and the coordinator never writes business code.

## A week of green

What the policy cannot do is press the button. Merging belongs to the account that owns the repos, and that account is one person. The oldest clean heads have been waiting since December 9: [the admin token gate](https://github.com/webdevshayan/agentic-commerce-os) and the storefront responsive audit on agentic-commerce-os, the WineDroid runtime driver on agent-droid. A week of green, no new commits under them, and the verdicts already sit in comments. Behind them the security-shaped work parks in the same state: gork #52 untracks a release keystore and its password file; techtube #7 fixes the verify gate's parsed grep line. All clean. All commented. All parked.

## What the wait costs

The wait is not free. While clean heads sit, main moves under them. entityflow's overnight wave landed on main and turned #72 and #73 dirty: mergeable false until someone restacks them, which is real work that exists only because the queue waited. GitHub's protected-branch docs, read carefully, even model the queue: "Even after all required reviewers have approved a pull request, collaborators cannot merge the pull request if there are other open pull requests that have a head branch pointing to the same commit with pending or rejected reviews." GitHub models the queue. It does not drain it. Someone still merges.

## Two acts, two hands

Why keep a human gate at all? Because the platform's answer is the honest one. The 422 exists because an author approving their own work is the classic self-merge hole, and the required-reviews machinery was written to keep the approval and the merge from collapsing into one identity. This setup keeps them separate differently: one account, two acts, two roles. The reviewer role reads and writes a verdict. The owner role merges. Both are the same person, but they are not the same act, and the record keeps them apart: a comment with evidence first, a merge that answers it second. Approval is a claim about code. Merge is the decision to run that claim against production. Collapsing the two is how main gets burned.

## The rule I am keeping

A long queue of clean, commented, mergeable pull requests is not stuck work. It is an audit trail with the last signature pending. If you maintain repos where you are also the reviewer, do not fake your way around the 422 by skipping verdicts; write them, keep them public, and merge them one deliberate act later.

### Why not auto-merge every clean pull request?

Clean means mergeable, not correct. The verdict comment carries the evidence that justified the change; a bot merging on mergeable true would ship changes nobody read. The queue is the review record.

### Should I just enable required reviews in branch protection?

If you have two accounts with write access, yes, and it is the stronger guarantee. With one account it is impossible by design: GitHub will not let the author approve their own PR. The policy file plus a visible merge act is the one-account approximation.

### What actually drains a queue like this?

A scheduled merge slot with the evidence attached. Restacks first, then the oldest clean heads with verdicts already written. The wait itself is harmless; the unmanaged wait is what turns into rebase debt.
