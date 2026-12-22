---
title: "Laravel Rust: the monolith just got a compiler"
description: "Laravel shipped a full-stack Rust framework: Axum, Tokio, compile-time queries, 18x throughput in beta. Here is what it actually changes for the way we build."
date: "2026-12-09"
tags: ["laravel", "rust", "frameworks"]
tags_line: "rust · laravel · frameworks · backend"
prev_slug: "bun-audit-red-herring"
prev_title: "bun audit was a red herring: what actually broke CI"
next_slug: "cap-per-request-llm-fanout"
next_title: "one resolve request could fire 124,750 paid LLM calls"
---

Laravel rewrote the whole framework in Rust, and the practical consequence is that schema mistakes become build errors instead of production incidents. Not a bridge, not a side project: the routing, the models, the queues, the auth, the broadcasting, all of it compiled to machine code. It shipped in beta under an MIT license, and the first benchmarks are rude.

The same application, on the same infrastructure, does 1,774 requests per second in Rust and 97 in PHP. Memory drops from 134MB to 16MB. A scale-to-zero instance wakes in 154ms instead of 712ms. Median latency goes from 78ms to 62ms. Those are Laravel's own numbers from [the announcement page](https://laravel.com/rust), measured on Laravel Cloud with the methodology printed right there, so discount them if you want. Even at half of that, the gap is not a tuning problem. It is an interpreter problem.

## What the compiler actually buys you

The framework sits on Axum and Tokio, so every handler is async and a query waiting on the database never blocks a thread. That part I expected. The part that changes how I work is the model layer.

Models are Rust structs. Columns are typed. Write `Post::votes.gt(100)` and the compiler checks the column and the comparison type before the program builds. Compare a string to an integer column and the build fails. Change a migration and every handler that touches the old shape fails the build too. In PHP Laravel you discover all of that at runtime, in production, hopefully in staging first.

For humans this is a nice safety net. For coding agents it is the difference between shipping and praying. An agent can write ten handlers, run cargo check, and get the full list of schema mistakes in one pass, with no database running. Laravel clearly knows this: every new app ships with AGENTS.md, CLAUDE.md, and focused agent skills under `.agents/skills/` covering models, validation, queues, and testing. The crate even bundles the Markdown docs matching your Cargo.lock version, so an agent reads the real guide on disk instead of hallucinating an API from training data. Read that as a statement about who Laravel expects to write code in 2026.

## Durable workflows are the sleeper feature

Queues are plain structs with a `#[derive(Queueable)]` and a retry attribute. Fine, every framework has that now. The workflows are more interesting: a multi-day flow is one async function where each step checkpoints its result, `run.sleep(3.days())` actually sleeps for three days without holding memory, and the flow resumes after a deploy or a crash. Nobody wants to write the state machine for "email the user, wait three days, check if they converted, escalate to a human". Now it is twelve lines that survive a restart.

## No API layer, and that is fine

If you want React, Vue, or Svelte, Inertia ships in the box. A Rust handler returns a page component and typed props directly, with a `props!` macro and deferred props for the slow queries. No REST endpoints, no GraphQL schema, no client state sync. If you do not want a SPA at all, there are server templates with Jinja syntax, layouts, components, and fragment rendering for HTMX-style work.

The database layer keeps the classic Laravel ergonomics. One migration API covers PostgreSQL, MySQL and SQLite, so flipping the starter from Postgres to SQLite was one line in Cargo.toml and one line in the env file. Auth, authorization policies, social login through Google, GitHub and Microsoft, notifications over email, SMS and Slack: all in the box, same as PHP Laravel. The difference shows up when a schema drifts: rename a column and every handler still referencing the old shape fails the build, not the first unlucky user request.

I am rebuilding my portfolio as a Laravel Rust app right now, blog included. The scaffold is one command: install the CLI from [the installation guide](https://laravel.com/rust/installation), run `laravel new portfolio --rust`, and you get Postgres wired by default, SQLite one Cargo feature away, `laravel dev` running the server, the queue worker, and Vite together, and a health check at `/up` for the load balancer.

## The honest caveats

It is a 0.x beta and the docs say breaking changes before 1.0 are on the table. The Rust is idiomatic, so a PHP developer will feel the shape of Laravel in the new code, but you will read Rust error messages, and rustc does not do gentle. Scale-to-zero cold starts and queue behavior need production mileage before you bet a launch on them.

The bet I am making: the monolith did not die, it got a compiler. Typed models end to end, one deployable artifact, no API layer to keep in sync, and a build that refuses to ship a schema lie. That is the direction full-stack frameworks were already drifting; this just got there first.

### Is it production ready?

For new side projects, yes. For a launch with an SLA, wait for 1.0 or at least for your own load test, because it is a beta and the docs say so. The benchmark gap buys patience for the polish.

### Does my PHP app convert to it?

No, it is a rewrite, not a port. Blade templates, Eloquent scopes and PHP helpers do not translate. New apps and greenfield rebuilds are the realistic lane; expect to re-type your models as structs and re-learn the query API, which is where the safety comes from.

### Why does this matter for coding agents?

Because agents fail at runtime discipline, not at writing code. A framework whose compiler catches schema drift, and whose docs ship inside the crate matching your lockfile, turns agent-written handlers into something a reviewer can trust after one cargo check.
