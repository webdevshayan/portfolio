---
title: "Laravel Rust: the monolith just got a compiler"
date: 2026-12-09
tags: [rust, laravel, frameworks, backend]
description: "Laravel shipped a full-stack Rust framework: Axum, Tokio, compile-time queries, 18x throughput in beta. Here is what it actually changes for the way we build."
---

Laravel rewrote the whole framework in Rust. Not a bridge, not a side project: the routing, the models, the queues, the auth, the broadcasting, all of it compiled to machine code. It shipped in beta under an MIT license, and the first benchmarks are rude.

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

I am rebuilding my portfolio as a Laravel Rust app right now, blog included. The scaffold is one command: install the CLI from [the installation guide](https://laravel.com/rust/docs/installation), run `laravel new portfolio --rust`, and you get Postgres wired by default, SQLite one Cargo feature away, `laravel dev` running the server, the queue worker, and Vite together, and a health check at `/up` for the load balancer.

## The honest caveats

It is a 0.x beta and the docs say breaking changes before 1.0 are on the table. The Rust is idiomatic, so a PHP developer will feel the shape of Laravel in the new code, but you will read Rust error messages, and rustc does not do gentle. Scale-to-zero pricing is only native on Laravel Cloud; anywhere else you run it like any other Linux binary, which is a feature or a chore depending on your week.

Run `laravel route:list` once and you get it: compile first, route table second, no runtime magic anywhere in between. PHP Laravel spent fifteen years earning the batteries-included reputation. Rust Laravel starts with the batteries and now has to earn the ergonomics. Watch this one.
