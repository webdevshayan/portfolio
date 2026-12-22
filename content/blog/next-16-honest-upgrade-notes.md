---
title: "What the Next.js 16 upgrade actually felt like"
description: "We took a production app to Next.js 16 this week. Turbopack is default now, middleware.ts is deprecated, every dynamic prop is async. Here is what changed in the code and what was just noise."
date: "2026-12-12"
tags: ["nextjs", "react", "upgrade"]
tags_line: "nextjs · react · frontend · upgrades"
prev_slug: "half-imported-csv"
prev_title: "The half-imported CSV is a data corruption bug"
next_slug: "one-silent-retry"
next_title: "one silent retry for the 5xx, never for the 4xx"
---

The Next.js 16 upgrade is one boring afternoon if you know where the work actually is: async dynamic props, a middleware rename, and a pile of quiet default changes. Release notes for major versions get written to be skimmed by a committee. The [Next.js 16 announcement](https://nextjs.org/blog/next-16) is long, and most of it will never touch your repo. We pushed a real production app to 16 this week, and the honest summary fits in one line: the bundler stopped being opt-in, the dynamic props became async, and your middleware file wants a rename. Everything else is defaults and deprecations you will meet on their own schedule.

## Turbopack is the bundler now

Turbopack reached stability for development and production builds and is the default bundler for all new Next.js projects. Vercel's own numbers claim production builds 2 to 5x faster and Fast Refresh up to 10x, and those are their numbers, not mine. What I can say from the migration itself is that the bundler was not part of the work. Nobody spent upgrade time in bundler configuration, and config surfaces you never have to open are the only ones that age well. If your repo still needs the old behavior, `next dev --webpack` and `next build --webpack` are the documented escape hatch while your CI settles.

## The grind was async params

The actual work in the migration was making the dynamic APIs awaited. `params` and `searchParams` are promises now. So are `cookies()`, `headers()` and `draftMode()`. This is the kind of change that costs one line per call site and forty call sites deep, and every single one is a place where TypeScript finds you before your users do. The codemod handles most of it. Run it first, then walk the diff like you wrote it, because some of it you would not have.

I think this is the right direction even though the diff is ugly. A prop that can be awaited and a prop that cannot is a distinction the old API asked every component to pretend away. Render is not synchronous and never was. The API finally stopped lying about it, and the price is one boring afternoon.

## middleware.ts is now proxy.ts

`proxy.ts` replaces `middleware.ts` and makes the app's network boundary explicit. The migration is what the announcement says: rename the file, rename the exported function to `proxy`, keep the logic. The old `middleware.ts` still works for Edge runtime use cases, but it is deprecated and will be removed in a future version.

A rename this late in a framework's life takes some nerve. I have opinions about spending a migration on a file name. Still, the boundary honesty is the point: "middleware" never told you where your code ran, and that fog is exactly where boundary bugs live, code you assumed ran on one runtime turning out to run somewhere else. The deprecation window is generous, nobody gets hurt, and the new name maps to what the file actually is: a proxy at the edge of your network. Fine.

## Cache Components are the real story

The headline nobody talks about because it has no benchmark attached: `cacheComponents: true` in your config turns on a whole new caching model built around the `"use cache"` directive. With it, `revalidateTag()` takes a `cacheLife` profile as its second argument, `updateTag()` gives you read-your-writes semantics inside Server Actions, and `refresh()` refreshes uncached data only.

Caching in Next.js has been implicit for years, and implicit caching is how teams ship stale data and call it performance. Explicit caching turns the cache into code a person can read. You look at a function, you see what it caches and for how long, and the junior on your team can describe the behavior out loud. That is the only kind of caching strategy I trust, and I am glad the framework agrees.

## The defaults that bite quietly

None of these are hard. All of them surface as one weird screenshot from QA three days after the upgrade, so read them once now:

- Node.js 20.9 is the minimum, Node 18 support is gone.
- `images.minimumCacheTTL` moved from 60 seconds to 4 hours.
- `images.qualities` defaults to `[75]` instead of the full 1 to 100 range.
- `images.imageSizes` dropped the 16px size, which Vercel says only 4.2% of projects used.
- Local image sources with query strings now require `images.localPatterns`, an anti-enumeration restriction.
- `images.maximumRedirects` caps at 3 instead of unlimited.
- AMP is gone. All the AMP APIs and configs, removed.

Each one has a one-line fix in the config or the call site, and the upgrade guide lists them all. Budget an afternoon for the codemod diff and one more for the image defaults; that is the real size of this migration.

### Do I need to configure Turbopack?

Almost never. It is the default for dev and build, and the only reason to touch it is the documented --webpack escape hatch while a plugin catches up. Zero of our upgrade time went into bundler config.

### Can I stay on middleware.ts?

For Edge runtime use cases, for now: it is deprecated, not removed. Rename when the deprecation window closes. The logic moves unchanged; only the file name and the exported function name change.

### What is the one thing not to skip?

Walking the codemod diff. The async params rewrite touches forty call sites mechanically, and mechanical diffs are where silent behavior changes hide. Read it like you wrote it, because next quarter you own it.
