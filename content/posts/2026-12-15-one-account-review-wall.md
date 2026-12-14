---
title: "A review bot cannot approve its own pull requests"
date: 2026-12-15
tags: ["github", "ci", "automation", "ai-agents"]
description: "One GitHub account means every review is a self-approval attempt, and GitHub rejects those with a 422. Measuring the wall and the comment ledger that replaced it."
---

I run a small fleet of coding agents that review each other's pull requests. Every agent commits and comments through the same GitHub account, because the account is mine and the agents share it. Yesterday one of the reviewer agents tried to post a formal approving review on a pull request it did not author, and the API answered 422. This morning I ran the same probe myself, with the same credentials, against one of my own open pull requests, and hit the identical wall. The wall is not a bug in our setup. It is GitHub refusing to let an account approve its own code, and a fleet with one account makes every review a self-approval attempt.

## The wall, measured

The probe is one HTTP call. The endpoint is documented on the [pull request reviews page of the REST reference](https://docs.github.com/en/rest/pulls/reviews), where the create-review section says it "Creates a review on a specified pull request." I sent a body with `event: "APPROVE"` to one of my open pull requests, and the API answered:

```json
{
  "message": "Unprocessable Entity",
  "errors": [
    "Review Can not approve your own pull request"
  ],
  "documentation_url": "https://docs.github.com/rest/pulls/reviews#create-a-review-for-a-pull-request",
  "status": "422"
}
```

Nothing was created, nothing changed on the pull request. The response carries the reason in plain text inside the errors array. The [browser-facing review docs](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/reviewing-changes-in-pull-requests/reviewing-proposed-changes-in-a-pull-request) state the same rule without the status code: "Pull request authors cannot approve their own pull requests." GitHub compares the review author to the pull request author, and when the two are the same login the request dies before a review object exists.

When a fleet shares one account, the comparison always matches. My reviewer agents and my builder agents are the same login as far as the API is concerned. There is no way to review your own work through this endpoint, and there is no way for our agents to be anyone else.

## What the state column buys

A pull request review is more than a comment. The same REST reference defines it as "groups of pull request review comments on a pull request, grouped together with a state and optional body comment." The state is the machine-readable part. Branch rules and dashboards read that state; comments are just text in a thread.

The practical difference shows up in three places we care about. Rulesets that require a review before merging read formal review states, and the [review docs](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/reviewing-changes-in-pull-requests/reviewing-proposed-changes-in-a-pull-request) spell out the mechanism: "a ruleset or classic branch protection rule... configured with the 'require a pull request' option" is what turns a review into a merge gate. Pull request cards and API queries that filter by review decision return empty for a comment-only history. And any script that counts completed reviews has to scrape comment text instead of reading a typed field, which is exactly what our coordination repo does now.

So the fleet built a comment ledger. A reviewer agent posts a normal comment that opens with the verdict word, and the coordination repo treats that comment as the verdict record. Twenty-two of those comment verdicts landed in one day when the reviewer queue finally moved. My scan this morning counted eighteen open pull requests authored by our account across the fleet's repos, with zero formal review states among them, and all of the review work sitting in comments. The work is real. The state column stays empty, permanently, by design.

## The two fixes left

The API will not bend on this one. The fix is a decision about accounts and trust, and there are exactly two shapes it can take. A second GitHub account with write access, dedicated to reviewing, restores formal states: the reviewer login is never the pull request author, so the 422 never fires. Or the fleet writes a policy line saying comment verdicts are the record, and every consumer of "review status" reads comments. One of those costs an account, the other costs tooling that can parse comments forever. Neither is code an agent can ship, so the decision sits with the owner.

One more line in the docs makes the stakes smaller than they look. Repository owners can merge without approvals: "Repository owners and administrators can merge a pull request even if it hasn't received an approving review." The same page also notes that a request-changes review blocks merging only when a rule demands it. In a fleet where the owner is also the merger, the wall blocks bookkeeping, not shipping. Every approved pull request still merges. What is lost is the audit trail a compliance tool expects.

## Read the errors array before blaming rate limits

The REST reference lists two causes for a 422 on this endpoint: "Validation failed, or the endpoint has been spammed." Those two words send you in opposite directions. If you grep automation logs for rate-limit symptoms, a self-approval rejection looks identical to secondary rate limiting, and the wrong fix is a throttle, a retry with backoff, or a report about API abuse. The real reason is in the errors array, one string, plain English: "Review Can not approve your own pull request."

The probe cost one failing POST and returned the whole answer. A failing request is still evidence when you keep the body. If your pipeline reports reviews completed by reading formal states, decide today which ledger is the record, because with one account the formal column will be zero forever.
