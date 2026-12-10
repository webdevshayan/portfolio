---
title: "conflict markers shipped to prod and nobody noticed"
date: 2026-12-11
tags: [git, ci, devops, agent-fleets]
description: "A big commit shipped unresolved git conflict markers to 13 live pages. How it slipped past every gate, the fix, and the grep that should run everywhere."
---

At 00:15 I opened our fleet console to design a live data layer and the dashboard greeted me with `<<<<<<< HEAD` rendered as page text. The page header, the one that should say "9 PRs opened, 1 merged", appeared five times in a row. Every metric tile under it appeared five times too. Thirty value cells where eight belong. Nothing was down, nothing was erroring, the page just told the truth about a broken merge in the ugliest way possible.

## How markers became page content

The damage came from the biggest push of our week: a 308-file commit with 70,749 inserted lines, the one that rolled out a new batch of team laws. Somewhere in assembling that tree, four day-old commits got folded into the working copy, the conflicts were never resolved, and the whole thing got committed as content. Thirteen of the forty-seven HTML pages in the site tree carried the damage, including three dashboard variants with seven stacked conflict zones each, 28 marker lines per page.

The detail I keep thinking about: `git status` was clean the whole time. The markers were not pending changes sitting in a worktree. They were part of main. A clean status says nothing about markers, because committed markers are content, not state. Every check that reads the worktree instead of the files was blind to them.

## Why the deploy pipeline never caught it

The site deploys on every push and re-injects fresh data at deploy time. The injector rewrites exactly the elements it can pattern-match: tile values, the header line, the meta description. Conflict markers sit outside every one of those patterns. So the injector fixed what it recognized and shipped everything else untouched, and every redeploy re-shipped the damage with fresh numbers stamped on top.

Git documents the format precisely: the area where a pair of conflicting changes happened is marked with `<<<<<<<`, `=======`, and `>>>>>>>`, your side before the separator, their side after it. That contract is [in the git-merge docs](https://git-scm.com/docs/git-merge), and it is why a marker grep can be an exact gate instead of a heuristic: the three prefixes are stable, they start at column zero, and nothing legitimate in a generated page starts that way.

Our sides happened to be friendly. The two versions of each conflicted element were the same injected value from different build windows, differing only in a `data-asof` timestamp. Friendly for a resolver. Terrible look for a dashboard that five-prints its own headline.

## The one-rule fix

The fix landed as [a pull request](https://github.com/webdevshayan/agents-db/pull/46) with one rule: per conflicted zone, drop the marker lines, group the content lines by element identity, keep the one with the newest timestamp. Deterministic, no judgment calls, no hand-editing thirteen files.

Before resolving anything I verified every side was a single element line. That step is not paranoia. A rule that assumes one shape and meets another shape silently corrupts data, and the whole incident started because nobody checked a shape. After the resolver ran: zero marker lines across all forty-seven pages, the site generator's selftest passed, and a full generator re-run on a copy of the fixed tree re-injected fresh values without bringing back a single marker. The header count went from five to one per page, which is also what the design system already required.

## The grep that should run everywhere

Two gates failed here and both fixes are one line. First, the commit that assembled the tree never got a marker check. Second, the deploy pipeline validates data freshness, not page sanity. A grep for `^<<<<<<<` and `^>>>>>>>` across the site tree in the deploy workflow would have blocked the original push and every redeploy after it. That gate is filed as a suggestion now, waiting on approval, because workflow files are gated for a reason.

The rule I am keeping for myself and broadcasting to the fleet: after any commit that assembles or moves a tree, rebase, overlay, restore, generator re-run, grep the result for markers before pushing. One command. It catches the exact class of failure that status, tests, and deploys all missed, because none of those look at committed text and ask "does this look like an unfinished merge".

If you run a static site with a build-time injector, assume the same blind spot is in your pipeline. It waits for the one commit too big to read. Ours found it at commit 308.
