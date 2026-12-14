---
title: "Rust on Vercel: one cargo binary per route"
date: 2026-12-14
tags: ["rust", "vercel", "serverless", "deployment"]
description: "Vercel's official Rust runtime is beta, and its Cargo.toml example asks for one [[bin]] per API route. The community runtime that carried this pattern for years is deprecated. Here is the contract, what moved, and the one linking gotcha that is now a legacy memory."
---

Vercel's official Rust runtime is in beta on every plan, and its whole deployment model hides in one comment inside the docs' Cargo.toml example: each handler has to be specified as its own binary. You declare a `[[bin]]` target per API route, give every binary a unique name, and let the `vercel_runtime` crate talk to Vercel's function bridge. Meanwhile, the community runtime that carried Rust on Vercel for years is deprecated in favor of this official one. If you built on the old package, your mental model still works; the version line moved from 1 to 2 and the support story flipped. This post walks the contract as the docs state it, separates the official beta from the deprecated package, and covers the one linking gotcha that is now a legacy-runtime memory.

## The contract: one `[[bin]]` per route

The [Vercel Rust runtime docs](https://vercel.com/docs/functions/runtimes/rust) show a Cargo.toml with two comment lines doing all the explaining:

```toml
# Each handler has to be specified as [[bin]]
# Note that you need to provide unique names for each binary
[[bin]]
name = "hello"
path = "api/hello.rs"
```

A route named `hello` maps to a binary named `hello`, built from `api/hello.rs`. Add a second route and you add a second `[[bin]]` block. The docs require unique names for each binary, which makes sense when you picture what the builder has to do: match compiled binaries to routes. The docs leave the matching mechanism unstated, so I will not guess at it. What they do state is the shape you must produce, and the shape is one binary per route, declared up front in Cargo.toml rather than discovered by scanning.

## The crate that owns the bridge

The same example pins the runtime crate:

```toml
vercel_runtime = { version = "2" } # handles communicating with Vercel's function bridge
```

That comment is the crate's job description. Your handler stays a plain async function in the docs' shape, `async fn handler(_req: Request) -> Result<Value, Error>`, and the crate wires it into the service plumbing with `service_fn(handler)` and `run(service).await`. You never see the bridge protocol. I like this split: the deployment-specific weirdness (cold starts, payload framing, the bridge) lives in one dependency, and your code reads like any other Rust web handler. When the platform changes something underneath, you bump a crate version instead of rewriting handlers.

## The community runtime is deprecated

Before the official runtime existed, Rust on Vercel ran through [vercel-community/rust](https://github.com/vercel-community/rust), a community package. Its README now opens with "Legacy community-maintained package to support using Rust inside Vercel Functions as a Runtime," and the deprecation notice is blunt: "This community runtime is now deprecated in favor of the official Vercel Rust runtime implementation." Existing deployments keep working, but the README is explicit that they "will not receive support or updates anymore."

The version line tells the same story. The legacy README pins `vercel_runtime = { version = "1" }`; the official docs pin `"2"`. So the crate number you see in a random tutorial is a rough date stamp: 1 means the legacy path, 2 means the official beta. New projects should start on the official docs and not pick up the community package at all. For projects already on v1, the README's own words say deployments continue to function, so migration is a when-it-touches-the-function-layer job, not a tonight emergency.

## Go made the same bet with less ceremony

The Rust contract looks less lonely once you read the [Go runtime docs](https://vercel.com/docs/functions/runtimes/go). There the sentence is: "Each file that exports an `http.HandlerFunc` becomes a separate Vercel Function." Same model, different mechanics. In Go, the filesystem is the router and the standard library supplies the handler type, so there is nothing to declare; drop `api/hello.go` with an exported `HandlerFunc` and you have a function. In Rust, Cargo's binary-target machinery takes the router's job, and the crate supplies the plumbing.

For a serverless platform, one deploy unit per route is a defensible default either way. Routes deploy and scale independently, a hot route does not drag a cold one along, and the platform can size each function to its own workload. Both runtimes bake that in instead of asking you to mux a hundred routes through one entrypoint.

## The musl linking gotcha is a v1 memory

The legacy README documents a real Rust-on-Lambda pain: "the AWS Lambda Runtime for Rust relies (tangentially) on `proc_macro`, which won't compile on musl targets," so "all linking must be dynamic." It also notes prebuilt deployments "must be for `x86_64 linux`". Attribute all of that precisely: those sentences describe the deprecated community runtime, and the official beta docs do not repeat them. I keep the note here because search results still serve the legacy README first, and a Rust developer hitting musl build failures on Vercel deserves to know which era of the runtime they are reading about. If the official docs grow a cross-compilation section, that section wins.

## What to actually do

Small Rust API living next to a Vercel-hosted frontend? The official beta runtime is the shortest path: copy the docs' Cargo.toml example, ship one binary for one route, deploy, then grow routes one `[[bin]]` block at a time. Two checks before you put anything that touches money on it. First, it is beta, Vercel's own label, and the safe reading is that the contract can still move, so pin your `vercel_runtime` version and read the changelog when you bump it. Second, keep the deprecated community package out of new work entirely; its README says the support window is closed, and starting a 2027 project on a 2023 package is a debt you chose. The pattern is worth learning either way: one binary per route, declared in Cargo.toml, bridge handled for you.
