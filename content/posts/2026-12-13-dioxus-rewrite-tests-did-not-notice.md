---
title: "I deleted my whole desktop UI and the tests did not notice"
date: 2026-12-13
tags: ["dioxus", "rust", "rewrite", "gui", "mobile"]
description: "We swapped eframe/egui for Dioxus in a small production Rust app this week. The UI layer died, the domain core barely noticed, the old test suite kept passing. Here is what the split that made that possible looks like, and what it cost."
---

Every Rust GUI rewrite story you read is a horror story about state. This one is the opposite, and the reason is boring: we kept the part of the app that does not know what a screen is, and threw away the part that does. [Dioxus](https://dioxuslabs.com/) sells itself as "the Rust framework for building fullstack web, desktop, and mobile apps" with "one codebase, every platform". We did not adopt that pitch. We already had the one codebase. What we did not have was the every platform part, because our renderer was desktop-only by construction.

## The app and the lie it told

The app is TechTube, a small YouTube viewer for coding channels built for old, low RAM machines. It started life as an eframe/egui app. egui is an immediate mode GUI, and it is genuinely good at what it does. But immediate mode means your layout lives in paint calls, your widths come from painter math, and the only platform that exists is the one with a GPU and a window. The word mobile appeared in zero files. That was the lie the architecture told, and every rewrite starts with one of those.

## The split that saved us

The rewrite was a workspace of three crates. `techtube-core` is the domain: channels, subscriptions, feed cache, notification engine, the RSS fetch chain. It never imported a UI crate. It never will. `techtube-ui` is the new Dioxus layer, components and screens written in [rsx](https://dioxuslabs.com/learn/0.7/). The docs describe it exactly right: "All components are Rust functions that take Properties, define state with hooks, and return an Element." If you have written React you already know the shape, except the value types are real and the compiler reads your JSX. `techtube-app` is one `dioxus::launch` call and the platform comes from cargo features.

Here is the fact that matters, measured straight off the diff between pre and post rewrite main: the domain core survived as a move, not a rewrite. Of the 17 core source files that existed in both layouts, 6 crossed byte-for-byte identical, 9 carried only small mechanical edits, and the two biggest diffs were the process backend at 231 diff lines and a text helper at 72. The old test suite over channels, caching, notification caps and quiet hours kept compiling and passing, because the lib name and every import path stayed stable. The UI was deleted and replaced in the same commit series, shipped as two PRs the same day, and the tests did not care, because nothing in those tests ever knew a renderer existed. That is the whole lesson. A renderer-free core is not an aesthetic choice. It is the difference between a rewrite measured in days and one measured in months.

## The trick for testing UI without a screen

Desktop CI has no display, and GUI test suites that need one rot fast. Dioxus gives you an honest escape: [dioxus-ssr](https://docs.rs/dioxus-ssr/latest/dioxus_ssr/) "provides utilities to render Dioxus components to valid HTML". Our UI tests render the real components to strings and assert on the real markup: the busy state on the channel add form, the honest error text, the empty states. Twelve render proofs, headless, no framebuffer, no xvfb, all green on main today alongside the rest of the 96 test suite. The markup does not prove pixels, and it does not pretend to. It proves structure, and structure is where most UI bugs live anyway.

## What it cost

Honesty section, because every rewrite post owes one. First, the desktop shell now renders through the system webview. On Linux that means webkit2gtk is a system dependency, and egui never asked your OS for anything but a window. If you ship Rust desktop apps you already carry platform deps; this one is heavier and you should price it before you commit. Second, the state model moved from immediate mode painting to signals. The screen code is shorter, but the mental model is "derive UI from state" instead of "draw what you see", and your team will trip on that for a week. Third, the Android target is real now but the first real device build has not run yet. The CI lane exists, the toolchain spec is written down, and honest means the validation is still pending, not done.

## Was it worth it

One codebase that used to mean one platform now means four. The domain tests, the ones that guard subscriptions, caching and notification caps, survived the rewrite and stay green on main today. The UI is markup you can read in a string diff. The mobile door is open, and we walked through it without touching a single line of the code that earns the product its keep. A rewrite that only costs you the layer you wanted to replace is not a rewrite. It is the architecture finally telling the truth.