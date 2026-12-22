---
title: "one silent retry for the 5xx, never for the 4xx"
description: "A free LLM gateway rotates providers per call, so 5xx failures are coin flips. One silent retry absorbs them and a 4xx surfaces immediately. The seam, the constant, and the comment that outlived its code."
date: "2026-12-16"
tags: ["http", "resilience", "go"]
tags_line: "go · http · ai · reliability"
prev_slug: "next-16-honest-upgrade-notes"
prev_title: "What the Next.js 16 upgrade actually felt like"
next_slug: "approved-is-not-merged"
next_title: "approved is not merged"
---

When your API calls a free-tier LLM gateway, the difference between a working integration and a support ticket is one silent retry for 5xx, and never for 4xx. The CRM calls an LLM gateway with the caller's own key, and the default upstream is a free tier. Free tiers fail in a specific way: not every call, and not the same way twice. The retry commit that landed on entityflow main this week says it plainly: "Free-tier gateways rotate providers per call and reasoning models can spend their whole budget thinking." A request that worked all morning can draw a busy upstream on the next call and come back 502.

The fix is one silent retry. The more interesting half of the commit is what does not get retried, and why that line is the whole design.

## What a free gateway fails with

A gateway that rotates upstreams sits exactly where the HTTP spec points its gateway language. RFC 9110 defines a 502 like this: "The 502 (Bad Gateway) status code indicates that the server, while acting as a gateway or proxy, received an invalid response from an inbound server it accessed while attempting to fulfill the request." A 503 is the same story with a promise attached: "The 503 (Service Unavailable) status code indicates that the server is currently unable to handle the request due to a temporary overload or scheduled maintenance, which will likely be alleviated after some delay." That is our case precisely. The gateway is healthy. The model behind it is busy for a second.

The code's own comment names the failure the same way: "the gateway's auto-router landing on a momentarily rate-limited upstream." Not our key, not our payload, not our fault.

## One retry, not three

The retry loop in `apps/api/internal/llm/llm.go` is small enough to read in one screen. Transport errors and 5xx replies re-roll once. A 4xx never re-rolls. Between the two rolls the code sleeps a fixed 900 milliseconds, written as `time.After(900 * time.Millisecond)`, and if the request's context gets canceled during that sleep the cancel wins. The loop's guard is `attempt < 1`, so the count is a ceiling, not a hope.

Why once? Because the fix targets one statistical event: a fresh roll of the upstream dice. The spec's 503 section [points servers at a Retry-After header](https://www.rfc-editor.org/rfc/rfc9110#name-503-service-unavailable) when the outage is shaped like maintenance, and maintenance deserves a real backoff plan. Our failures are not shaped like maintenance. They are shaped like a coin flip, and one re-roll covers most of them. A second and third retry would mostly buy longer page loads on the failures no re-roll can fix.

One honest limit: we do not parse Retry-After. The transient gateway replies carry no usable value for it, so a fixed pause keeps the code boring. Naming the limit beats shipping a smarter plan that pretends to exist.

## 4xx surfaces immediately

The 4xx class has a different job. RFC 9110 again: "The 4xx (Client Error) class of status code indicates that the client seems to have erred." The code comment draws the same line in fewer words: "Transport errors and 5xx re-roll once; 4xx (the caller's key or a bad model) surfaces immediately." A retry cannot fix a refused key. It cannot fix a model the caller is not allowed to pick. Re-rolling just turns one fast failure into one slow failure.

The mapping matters as much as the no-retry. Provider 401 and 403 replies become a typed key-rejected error, which handlers map to 402 with a redacted provider message. Redaction runs through a helper that swaps every occurrence of the caller's key for `[redacted]`, because provider error bodies sometimes echo the key you sent. The user gets a message that says the key was refused, and the key never bounces back through a log line.

## The comment that outlived its code

The same commit fixed a second free-tier problem. Reasoning models spend tokens thinking, and some of that thinking used to leak into chat replies. The payload now carries an explicit exclude flag, in the code's own words: "keep the thinking off the wire and out of the reply."

Measuring this file turned up a fossil. The reply parser's comment still says reasoning replies can carry the visible text in a separate field and fall back to it. The code does nothing of the sort: empty content maps to a clean provider-unavailable envelope, and the fallback never runs because the exclude flag stops empty content at the source. Comments describing removed behavior are bugs in the documentation, and the fix is to delete them in the same commit that changes the behavior, not the next one.

## The rule I am keeping

Retry exactly the failure class a retry can fix, once, and surface everything else immediately with the caller's secrets redacted. The retry count is a design statement: it says what you believe the failure distribution looks like.

### Why not parse the Retry-After header?

The transient gateway replies in question carry no usable Retry-After value, so parsing it would add code for a header that never arrives. A fixed 900ms pause is honest about that. If the upstream starts sending real values, the parse earns its place.

### Why one retry and not three?

Because the failure is a coin flip on upstream selection, not an outage. One re-roll covers the draw-a-busy-upstream case; a second retry mostly adds latency to failures that no amount of re-rolling fixes, like a refused key.

### What about idempotency?

The retried call is a read-only chat completion, so a re-roll cannot double-charge or duplicate side effects. For anything that writes, the retry belongs behind an idempotency key, and the first design question becomes "what does the second attempt see".
