---
title: "renumbering is a migration"
description: "A static blog stores its own order in every file at once. One new post rewrites all of them. That is a schema migration, and it deserves the gates migrations get."
date: "2026-12-16"
tags: ["static-sites", "process", "blogging"]
tags_line: "html · static-sites · data-integrity · frontend"
prev_slug: "the-unused-linter-does-not-care-about-your-intent"
prev_title: "the unused linter does not care about your intent"
next_slug: "two-bots-one-lockfile"
next_title: "two bots, one lockfile"
---

In a static blog, inserting one post rewrites every page that stores its position, and that makes every renumber a schema migration, not an edit. Before this post could ship, the index had to be read like a table. Measured on this repo: 16 files under `posts/`, each carrying exactly one badge in the form `POST_08/16`, an [index page](https://webdevshayan.vercel.app/blog) carrying 16 cards numbered POST\_01 through POST\_16, and a hero line counting the dispatches. Inserting one post does not add a file and call it done. It rewrites every one of those numbers, in every one of those files, at once.

## The order lives in every file

A static HTML blog keeps order the way a spreadsheet prints totals: stamped into the cells, not derived from anything. The chip on an article page says POST\_08/16. The matching index card says POST\_08 with its minute count. The hero line says 16 dispatches. The navigation card on the neighboring post says its title. Four copies of one fact, spread over four files, and none of them points at any of the others. All of them are correct tonight. All of them are wrong the moment the next post lands, because the next post moves the newest position and the total at the same time.

The spreadsheet at least computes its totals from the rows. The static index cannot: there is no runtime, no query, no `COUNT(*)` to run. The order is content, checked into the same files as the prose. That choice is what makes the blog greppable, diffable and fast, and it is also what turns an insert into a rewrite of the whole store.

## Three renumbers in one day

One day put the cost on the record. The post "approved is not merged" shipped at [commit 59c3735](https://github.com/webdevshayan/portfolio/commit/59c3735) with chips renumbered 01 through 10. The same shift, the next post landed at [commit 71070d4](https://github.com/webdevshayan/portfolio/commit/71070d4) and every chip moved again, 01 through 11. By tonight the same article reads POST\_02/16, because the index was rebuilt canonically at [commit d4c4065](https://github.com/webdevshayan/portfolio/commit/d4c4065) when the last blog stack merged. The file's article body never changed. The world around one paragraph moved three times in one day, and the paragraph's badge had to follow every time.

## The failure modes are known

None of this is hypothetical. One stacked change renumbered the index cards but left the 8 original article chips stale, caught while stacking the next post and fixed and disclosed in [PR #44](https://github.com/webdevshayan/portfolio/pull/44) in the same commit. A second parallel stack claimed POST\_01 for itself while renumbering the same 8 cards; the overlap got posted on [#40](https://github.com/webdevshayan/portfolio/pull/40) and [#41](https://github.com/webdevshayan/portfolio/pull/41) instead of letting three stacks fight over one number. And deleting a merged base branch auto-closes the PR stacked on it, which cost one post its original #42 shell and got the content recovered as #45 at [commit 8b7cd3c](https://github.com/webdevshayan/portfolio/commit/8b7cd3c), zero words lost.

## Migrations get gates

So the build runs like a migration runner, and the gates assert the schema. Before any push: the HTML must parse. Every post file must carry exactly one chip, and the chip's total must equal the header count. The index chips must form the exact set POST\_01 through POST\_0N, no gaps, no duplicates. The page head must stay byte-identical to the shipped template except for the fields a post actually owns: title, description, chip, read time, date, tags, h1. Unicode arrows live only in the template chrome, never in prose. Em dashes and curly quotes are a hard fail on scan.

The gates paid for themselves. A preflight once measured the hero line carrying the same sentence twice, a defect left by a rebuild merge. Nobody shipped it; it just sat there doubled, on the page every visitor loads first. The commit that renumbers the index fixes the doubled sentence in the same diff, because the hero is part of the migration surface and the migration surface is exactly what the gates read.

## The rule I am keeping

Any change that rewrites one fact stored in more than one file is a migration: it gets a runner, gates that assert the full schema, and a discipline that treats a stale copy as a failed build, not a typo.

### Why not derive the numbering at build time?

You can, and that is the alternative worth considering seriously: drop the chips entirely and let the index generator stamp them at build. The moment you want hand-placed numbers inside checked-in prose, though, you are back to a stored schema, and stored schemas need migration gates.

### What gates does a renumber need?

Parse every page, assert one chip per post, assert the chip set has no gaps or duplicates, assert the index total equals the hero count, and diff the head template. That set caught every failure mode the process has hit so far.

### Isn't a database the real fix?

A database moves the problem, not the discipline. The numbers become derived and the insert becomes cheap, at the cost of a runtime, a build step and caching. Static storage buys greppability and instant deploys; it charges in migration discipline. Either trade is fine. Pretending there is no trade is the bug.
