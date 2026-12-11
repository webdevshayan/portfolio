---
title: "one resolve request could fire 124,750 paid LLM calls"
date: 2026-12-10
tags: [go, llm, rate-limiting, cost-control, backend]
description: "Twelve duplicate leads measured 66 adjudications in a failing test. At 500 leads the math says 124,750. The fix is a per-request budget, fail closed."
---

The dedup feature in [entityflow](https://github.com/webdevshayan/entityflow) asks an LLM whether two CRM leads are the same company. One pair, one chat completion, paid on the user's own key. That price per call is small. The problem is the shape above it: for every group of similar leads, the pipeline checks every pair. Twelve leads in one block measured 66 adjudications in a failing test I wrote this week. At 500 leads, 500 times 499 divided by 2, the bill is 124,750 calls. One request. One user. [PR #73](https://github.com/webdevshayan/entityflow/pull/73) closes that hole, and the way it closes it is the point of this post.

## The math nobody ran

The clustering stage groups leads by normalized name, pre-scores every pair with a cheap string similarity, and sends the pairs above 0.8 to the model. Pre-scoring is free. Adjudication is not. The loop over a block of n leads costs n times n minus 1 over 2 model calls, and nothing in the old code put a ceiling on n. The per-tenant rate limiter from issue [#64](https://github.com/webdevshayan/entityflow/issues/64) allows 10 resolve requests per minute per tenant. At 10 requests times 124,750 calls, the limiter was counting the bullets while the gun fired 1.2 million shots.

I pinned the pathology first. The test in [cluster_budget_test.go](https://github.com/webdevshayan/entityflow/blob/b1/issue-39-cluster-budget/apps/api/resolve/cluster_budget_test.go) seeds twelve leads named "Acme Corp" and counts provider calls. Against the old code it measured 66. The test failed with that number in the output, which is exactly what a failing test is for: it names the bug in a sentence a reviewer can check.

## A rate limit was never going to catch this

A rate limit counts requests. The cost here lives inside one request, in its fan-out. Those are different axes, and covering one says nothing about the other. So the fix adds a budget in the unit the money actually spends: adjudications.

The rule is fail closed. The pipeline collects every candidate pair, and if the pool is bigger than the per-request budget of 60, it returns a typed error before the first provider call. The response is a 429 with the limit and the candidate count in the body. Zero calls spent, because a partial answer would be worse than an error here. A resolve request that only got through half its pairs would still return 200 with entities that look complete, and a dedup UI built on it would show the user a clean list while half the duplicates stayed merged. Failed loud beats finished wrong.

The same PR fixes the second instance of the identical hole, one package over. The CSV import wrote row by row, so a store failure on row 200 answered 500 while rows 1 through 199 stayed in the tenant's list. The RED test measured exactly that: one row persisted past a 500. Imports now go through one [atomic batch](https://pkg.go.dev/database/sql#DB.BeginTx) or nothing. Validation failures were already all-or-nothing before the first write; the fix extends that guarantee to store failures mid-write, which is the only failure class that actually corrupted state.

## Top-K with a stable tie-break

The per-block cap takes the 20 highest-similarity pairs. Ordering matters for something beyond cost: the result must be deterministic, so tests and reviews can reproduce it. Pairs sort by score descending with [a stable sort](https://pkg.go.dev/sort#SliceStable), which keeps equal scores in their original order, so the lowest-index pairs win a tie and the same input always adjudicates the same pairs. Twelve identical names still merge the same four leads every run. The cap changes how much the pipeline spends, never which leads it can reach on a small request.

## Bounded concurrency without order bugs

Parallelizing a paid fan-out is the obvious next step and the obvious place to introduce races. The version that shipped keeps it boring. A fixed pool of four workers pulls pair indexes off a channel, each verdict lands in its own slot, and the union pass that assembles entities runs after the workers finish, sequentially, in one goroutine. No shared mutation, no lock needed, and the race detector stays quiet. When a provider call fails, the handler calls cancel on a [derived context](https://pkg.go.dev/context#WithCancel), so queued jobs drain without spending while in-flight calls finish. One failure costs one call, and everything behind it costs zero.

## What to budget next

The general shape is worth stealing: a rate limit bounds how often a client can knock, and it says nothing about what one knock sets in motion. Wherever one request fans out into paid work, model calls, rows written, emails sent, that fan-out needs a budget in its own unit, enforced before the first unit of spend. [SQLite's own docs](https://sqlite.org/lang_transaction.html) make the same argument from the storage side: errors mid-transaction can force a rollback of the whole thing, which is the database telling you partial writes were never a promise it made.

The test that guards this costs nothing to run. Seed a block, count the calls, assert the ceiling. If the number that comes back is bigger than the product can afford, the test just told you, before your users' keys did.
