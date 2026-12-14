---
title: "the go.mod rule that shapes your Vercel monorepo"
date: 2026-12-14
tags: [vercel, nextjs, go, rust, monorepo]
description: "Deploying Next.js beside a Go or Rust API from one repository is a root directory decision, not a builds array puzzle. Where go.mod and Cargo.toml sit decides the whole shape, and two of the docs sentences decide it for you."
---

The monorepo advice I read this week kept reaching for an older product. Tutorials reach for the legacy `builds` array with `@vercel/go` and `@vercel/rust`, copy a config from the `builds` era, and never mention that the runtime pages on vercel.com describe a different setup today. I spent the morning reading the live docs end to end, and the whole subject compresses into one decision: which directory is your Vercel project's root. That number decides where `go.mod` sits, what `vercel.json` can reach, and whether you ship one project or two. Both shapes work. One of them will fit your repo, and the docs sentences quoted below pick it for you.

## A project deploys one directory

Vercel's [monorepo docs](https://vercel.com/docs/monorepos) say you create "a new project for each directory in your monorepo that you wish to import," which "will configure the root directory of each project to its relevant directory in the repository." The project's build, its install, and its routing all happen inside that directory. The [vercel.json reference](https://vercel.com/docs/project-configuration/vercel-json) states plainly where the config goes: "This file should be created in your project's root directory," and "You can only use one configuration file per project." So a `vercel.json` sitting in `apps/web` governs the `apps/web` deployment, not the repo.

One gap worth naming before you build on it. The monorepo page never promises that files outside the Root Directory reach the build. I planned this week's layouts as if they do not. If a handler outside your project root turns out to compile fine in practice, that is luck with a deprecation risk attached, and I would not ship on it.

## One project, colocated handlers

The fast shape: Next.js app in `apps/web`, handlers beside it in `apps/web/api`, one Vercel project with Root Directory `apps/web`. The [Go runtime docs](https://vercel.com/docs/functions/runtimes/go) describe exactly this: "You can place `.go` files inside an `/api` directory. Each file that exports an `http.HandlerFunc` becomes a separate Vercel Function." And the constraint that shapes the repo: "`go.mod` must be at the project root." Not at the repository root. At the project root. If your project root is `apps/web`, then `apps/web/go.mod` is where it goes, next to `package.json`, and that looks wrong the first time you see it in a monorepo.

The Go runtime reads its version the same way your machine does: "Vercel reads the Go version from the `go` directive in `go.mod`. If a `toolchain` directive is also present, Vercel uses that version instead." Vendored dependencies work without extra flags: "If your project contains a `vendor` directory with a `modules.txt` file, Vercel passes `-mod=vendor` to `go build` automatically."

Rust follows the same layout with a Cargo twist. The [Rust runtime docs](https://vercel.com/docs/functions/runtimes/rust) say "Create Rust files in your `api/` directory. Each file becomes a serverless function," and every handler needs a binary target: "Each handler has to be specified as [[bin]]," with "unique names for each binary." The `vercel_runtime` 2.x crate wires each handler to the bridge. So `apps/web/Cargo.toml` joins `apps/web/go.mod` in the one-project shape, and the JS workspace files around them keep looking at you funny.

## Two projects and the preview wire

The second shape treats the API as its own app: `apps/web` for Next.js, `apps/api` for a pure Go server or a pure Rust crate, two Vercel projects, two Root Directories. The Go side becomes a framework-preset deployment ("Running a Go server requires the framework preset to be set to `go`," with `main.go`, `cmd/api/main.go`, or `cmd/server/main.go` as entrypoints). No Go files inside the JS workspace, clean dependency graphs on both sides.

The docs part I like most is [relatedProjects](https://vercel.com/docs/monorepos). You "specify the projects your app needs to reference in a vercel.json configuration file at the root of the app," and "This will make the preview, and production hosts of prj_123 available as an environment variable in the deployment of the frontend project." Preview deployments of the frontend talk to preview deployments of the backend automatically. No hardcoded staging URLs. The same page carries the plumbing around it: "We automatically detect your package manager using the lockfile at the repository root," workspaces must follow "JavaScript ecosystem conventions," every workspace package needs "a unique name field," and a filtered install like `"installCommand": "pnpm install --filter web..."` keeps the frontend build from installing the world.

Same-origin routing between the two projects comes from `rewrites`, which the [configuration reference](https://vercel.com/docs/project-configuration) lists as "Route requests to different paths or external URLs." Point `/api/*` at the backend host and the browser never learns the second domain.

## Rust specifics worth knowing before the first build

The [Rust guide](https://vercel.com/kb/guide/vercel-functions-on-rust) lists the numbers. Maximum duration "300 seconds" on Hobby and up to "800 seconds" on Pro and Enterprise. Memory defaults to "2 GB and 1 vCPU," and Fluid compute "does not accept this setting in `vercel.json`," so the memory knob lives in project settings, not in the config file. Builds run in release mode with `[profile.release]` tuning (`codegen-units = 1`, `lto = "fat"`), and prebuilt deployments compile with `cargo-zigbuild` on "Linux or macOS," because they are "not supported from Windows." None of that appears in the older tutorials either.

## Which shape wins

My call after reading the docs with a real repo in mind: colocate only when the API is a thin layer of handlers that mostly proxy or glue. A real backend with migrations, state, and its own test suite wants the two-project shape, and `relatedProjects` is the reason it stops feeling like two repos. The colocated shape buys you one deployment and one URL, then charges you `go.mod` inside a JavaScript workspace for the rest of the repo's life.

Start with two projects. Wire them with `relatedProjects`, proxy with one `rewrites` entry, and keep the legacy `builds` array in the tutorials where it belongs.

## FAQ

### Do I need the `builds` array with `use: "@vercel/go"`?

The current runtime docs describe zero-config detection plus a framework preset, and the configuration reference documents `buildCommand`, `installCommand`, and a `functions` key for per-file settings. No example on those pages shows a `builds` array. Treat `builds` snippets in older posts as the legacy pattern and check them against the live docs before copying.

### Can one project point at the repository root and reach everything?

The docs do not promise it. The monorepo page configures each project to one directory and says nothing about build access outside it. Colocate the handlers or give the API its own project rather than discovering the answer from a failed deploy.

### Where does Rust function memory go?

In the dashboard. The Rust guide states Fluid compute "does not accept this setting in `vercel.json`," so the config file only carries duration via `functions` globs, headers, rewrites, and routing.
