---
title: "min-w-0 and the 90px overflow dev mode never showed"
description: "A 28-combination viewport audit found a 90px horizontal overflow on one storefront page at one width. The whole fix was one Tailwind class. The story, with the numbers."
date: "2026-12-10"
tags: ["css", "responsive", "tailwind"]
tags_line: "css · tailwind · nextjs · frontend · testing"
prev_slug: "cap-per-request-llm-fanout"
prev_title: "one resolve request could fire 124,750 paid LLM calls"
next_slug: "conflict-markers-in-prod"
next_title: "conflict markers shipped to prod and nobody noticed"
---

The classic responsive bug is invisible on your monitor and 90 pixels wide on a phone, and the entire fix is usually one Tailwind class. A responsive audit I ran on a storefront built with Next.js and Tailwind measured 7 public pages at 4 viewport widths, 28 combinations, every one on a rendered production build driven by a real browser ([PR #5](https://github.com/webdevshayan/agentic-commerce-os/pull/5)). Twenty-seven combinations measured zero page-level horizontal scroll. One measured 90. The stats page at a 390px viewport scrolled sideways by exactly 90 pixels, and the whole fix was one class on the grid children: `min-w-0`.

## Why your dev server never shows this bug

You build the page on a monitor. The container has a max-width, the grid has room, every column fits, you scroll down once and call it done. The failure only exists when the viewport is narrower than the content insists on being, and nothing in your normal workflow puts you there. Dev data makes it worse. Seed rows have short names, the numbers are small, the charts are skinny. Production numbers are longer. The overflow was waiting for a real dataset or a real phone, and dev mode had nothing to show.

So the audit ran against a production build (`next build`, then `next start`), a seeded SQLite database, and real Chromium at 360, 390, 768, and 1280 pixels ([issue #1](https://github.com/webdevshayan/agentic-commerce-os/issues/1) lists the full scope). The measurement is one line of JavaScript in the browser: `document.scrollingElement.scrollWidth` minus `document.scrollingElement.clientWidth`. Zero means the page fits. Anything else is a bug with a number attached, which is exactly what you want in a report. "Looks fine" is not a measurement.

## The CSS rule that ate 90 pixels

CSS gives every grid item an automatic minimum width. The default value of `min-width` is `auto`, and for a grid item that resolves to the min-content size of what is inside it, so the item refuses to shrink below its widest piece of content ([MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/min-width)). That behavior is sensible until it works against you. One of the stats cards holds a chart, another holds a best-seller list. At two columns on a 390px screen the grid tried to make each column about 195 pixels wide, the cards' content floor sat higher than that, and the grid settled the argument by growing past the viewport. The page got a sideways scroll and the audit got a bug ticket with a real number on it.

The fix: `min-w-0` on the cards. The class sets the minimum width back to zero, the item is allowed to shrink, and the content inside wraps or clips instead of pushing the page out ([Tailwind's min-width docs](https://tailwindcss.com/docs/min-width)). One class, 90px of overflow gone. The checklist table in PR #5 shows the same stats page re-measured at all four widths after the fix: 0, 0, 0, 0.

## What the audit measured besides the overflow

Tap targets. Thirteen interactive controls on the storefront, from category chips to header icons to drawer quantity buttons to add-to-cart, measured 44 pixels tall at mobile widths, with desktop sizes untouched through `max-sm` variants. Apple's Human Interface Guidelines call for a hit region of at least 44 by 44 pt ([Apple HIG](https://developer.apple.com/design/human-interface-guidelines/)), so that is the floor the audit checks against.

Failure states. Every page that talks to an API now renders an error state with a Retry button, and the storefront's empty states share one component. The catalog retry got verified live: abort the `/api/products` request, watch the error state render, release the route, hit Retry, watch all 18 products come back. Sold-out add-to-cart gets a toast guard on top of the disabled button. None of that is responsive work, but the audit was already driving every page at four widths, and hardening the sad paths in the same pass cost almost nothing extra.

## The rules I keep from this one

Every layout claim carries a measured number: scroll width minus client width, per page, per width. A responsive checklist without numbers is a mood.

Grid and flex children get `min-w-0` by default in my code now. The class costs nothing to write and the bug it prevents costs an afternoon of staring at a page that works perfectly on your monitor.

Audits run against production builds with seeded data. Dev builds and cute seed rows flatter your layout, and flattery is exactly what you cannot afford at 390 pixels.

And the widths you audit are the widths you never use. Nobody on a desktop CI runner naturally opens a stats page at 390px, which is precisely why the bug survived every review.

### Why doesn't dev mode show the overflow?

Two reasons stacked: your monitor is wider than any phone, and dev seed data is smaller than production data. The overflow only exists when narrow viewport meets content that refuses to shrink, and dev has neither.

### What does min-w-0 actually do?

It overrides the grid item's automatic minimum size. By default a grid item will not shrink below its widest content, per MDN; min-w-0 sets the floor back to zero so the item can shrink and the content inside wraps or clips.

### Which widths should I audit?

At least 360, 390, 768 and 1280. The first two are real phone sizes your analytics will confirm, and 390px is where two-column grids usually break. Measure scroll width minus client width per page and treat anything above zero as a ticket.
