---
title: "oklch makes your hover states honest"
date: 2026-12-13
tags: [css, design-systems, frontend]
description: "Your color-mix() calls already blend in Oklab while your tokens still speak sRGB. That mismatch shows up as hover states and status pills that feel random. Fix it with measured numbers."
---

Your design system has a split personality and the browser is hiding half of it. If you write `color-mix(in srgb, var(--ok) 40%, transparent)` for a status pill, you picked the color space yourself. If you write `color-mix(var(--ok), white)`, you did not. The [color-mix() spec implementation](https://developer.mozilla.org/en-US/docs/Web/CSS/color_value/color-mix) defaults to `oklab` when you leave the space out, which means the browser quietly blends your carefully hand-tuned hex palette in a perceptual color space while your tokens live in sRGB. Two languages, one stylesheet. It works, which is the worst part. It works the way a foundation "works" when the survey was done in a different coordinate system.

## What oklch actually is

[oklch()](https://developer.mozilla.org/en-US/docs/Web/CSS/color_value/oklch) is the cylindrical form of Oklab: `L` for perceived lightness, `C` for chroma, `H` for the hue angle, plus an optional alpha. The `L` axis is the part that matters. In HSL, the `L` is lightness only in a formula sense; two colors with the same HSL lightness can look wildly different in brightness. In Oklab, `L` tracks what your eye actually reports. That property is not an accident. Björn Ottosson built Oklab in 2020 precisely because the older options each fail in a specific, documented way: HSV gradients produce "clear differences in lightness for different hues", CIELAB "predicted badly" on blue hues, and CAM16 was numerically fragile. His own summary of the requirement is the best one-line spec I have read: `L, C and h should be perceived as orthogonal, so one can be altered without affecting the other two`. The full write-up is on [his page](https://bottosson.github.io/posts/oklab/), and he notes browsers shipped it as part of CSS Color Level 4 and 5.

The syntax landed in the [CSS Color Module Level 4 spec](https://www.w3.org/TR/css-color-4/) in sections 9.2 and 9.4, and per MDN both `oklch()` and `color-mix()` have been available across browsers since May 2023. That is two and a half years of support for a function most stylesheets still treat as exotic.

## The bug I hit this week

I maintain a dark-mode dashboard theme with a token set: background, two surface levels, three ink levels, an accent, and the semantic colors for ok, warn, and danger. Status pills get their tint from `color-mix(in srgb, var(--ok) 10%, transparent)`. This is the boring, correct-looking setup that most projects ship.

It failed an accessibility audit. Not the accent, not the body text. The muted token. The one that renders timestamps, table headers, and every tiny mono label in the console. Measured with the WCAG relative-luminance formula against each surface it actually sits on: 3.70:1 on the elevated surface, 3.90:1 on the base surface, 4.04:1 on the sidebar. The [WCAG 2.2 contrast minimum](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html) requires 4.5:1 for normal text, and 11px mono labels are normal text, no matter how confident the design file looks. Large text gets a pass at 3:1, and the exception list is short: at least 18 point, or 14 point bold.

The fix was unglamorous. The dark muted token moved from `#71717a` to `#82828b`, measured again on every surface: 4.69:1, 4.95:1, 5.13:1. The light theme had the same problem in a narrower band (4.34:1 and 4.40:1 on two surfaces) and got `#6c6c74`. The light accent measured 4.49:1 on the sidebar, which is a number designed to make you argue with yourself, so it moved one step darker to 5.28:1 and stopped being a debate.

Here is the part that connects to the headline. After the contrast pass, I converted the chromatic tokens to oklch. Not as a rewrite: the hex stays as the first declaration and the oklch value sits on the line below it, converted from that exact hex. `#b8f53a` becomes `oklch(0.897 0.212 126.7)`. Old engines take the hex, modern engines take the override. Both render the same color on load. The difference shows up the moment anything mixes or interpolates, because the mixing now happens between coordinates that mean something.

## Why this makes hover states honest

An sRGB token set gives you no information about how a color will feel. You cannot look at `#eab308` and know how much brighter it is than `#f87171` without running the luminance math. In oklch, the numbers are the claims: `oklch(0.795 0.162 86)` says "lightness 0.795, chroma 0.162, hue 86 degrees" and those are perceptual quantities. When two status colors sit at similar `L`, your pill tints feel consistent. When a hover state raises lightness by a fixed `L` delta, every hover in the system pops by the same amount, because "pop" is a perceptual axis instead of a byte that happens to carry the green channel.

This is the same argument as spacing scales. Nobody hand-picks `13px` and `21px` and `26px` gaps in a serious system; they pick a 4px grid so the deltas compose. Color deltas compose too, but only in a space where the axes measure perception. Ottosson's design goal, "blending two colors should result in even transitions", is exactly the property a hover state needs. sRGB interpolation gives you the murky middle band you have seen on every cheap gradient. Oklab gives you the straight line your brain expects.

## The migration that is actually safe

Full-token rewrites are where design systems go to die, so do not do one. The safe path is three moves. First, keep hex and add oklch overrides only for the chromatic roles: accent, semantic states, links. Neutrals can stay hex, because their job is lightness and your contrast audits already verify that numerically. Second, be explicit in `color-mix()` calls. If you mean sRGB for a transparency tint, write `in srgb`. If you want perceptual blending, write `in oklab`. The [default is oklab](https://developer.mozilla.org/en-US/docs/Web/CSS/color_value/color-mix), and leaving your most important calls to a default you never read is how the split personality survives. Third, audit contrast per surface, not per token. A token does not have one contrast ratio. It has one per background it touches, and the audit table is cheap to script once you compute luminance in a function instead of eyeballing swatches.

The uncomfortable summary: your palette was never the design system. The deltas between your colors are the design system, and deltas are only trustworthy in a space that measures what humans see. Browsers have spoken Oklab for over two years. Your tokens should stop speaking only sRGB.
