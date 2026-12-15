---
title: "the responsive audit that writes failing tests first"
date: 2026-12-15
tags: [react, testing, frontend, responsive-design]
description: "A 65-cell viewport audit found two dead UI behaviors a 92-test green suite missed. Both got failing tests before fixes, and the grid is why."
---

The bug report was three words: the UI isn't responsive. That order is what opened [the responsive deep-audit issue](https://github.com/webdevshayan/entityflow/issues/62), and the interesting part is not the fix. It is the shape the work took. The audit became a grid of 13 surfaces times 5 viewports, run in headless Chromium against the production build, reading real geometry instead of eyeballing screenshots. The grid found two behaviors that were simply dead, and both of them sat inside a 92-test suite that was green the entire time. Neither bug got fixed on vibes. Each one got a failing test first, and the suite grew to 99 tests before the fixes landed.

## Green suites only measure what you thought to measure

The acceptance line in the issue is the whole method in one sentence: "screenshot checklist table committed to the PR body (measured viewport list, not estimates); zero page-level horizontal scroll at 360px." Measured, in this case, means `getBoundingClientRect` and `document.documentElement.scrollWidth` for every cell. Thirteen surfaces: the three list pages, the deals board with its query-param fallback, tasks, agents, search results, three detail pages, settings, and the upload flow. Five viewports: 360, 390, 768, 1280, and 2560 pixels. That is 65 cells, and every cell is a number, not an opinion.

A suite at 92 passing tests says the author asked 92 questions. It says nothing about the questions nobody asked yet. The audit grid is the machine that generates new questions, and on this codebase it generated two good ones.

## The backdrop that closed nothing

The shared [Modal shell](https://github.com/webdevshayan/entityflow/pull/79) sits under the deal, company, contact, and task forms. Its own source comment promised "backdrop click closes". The overlay had no click handler at all. Four components, one shared promise, zero wiring. Users could dismiss it with Escape and the close button only.

The test went red first: render the shell, click the overlay, assert `onClose` fired. On the shipped component it never fired. Then the fix, and the fix has one subtlety worth its own paragraph: a click handler on the overlay also receives every click inside the dialog, because those clicks bubble up. Close on everything and the modal dies when a user taps the first form field. The shipped guard is `event.target === event.currentTarget`, so the handler closes only when the tap lands on the backdrop itself and never when it lands on the dialog content. Two properties of one event, and that comparison is the entire feature.

## Escape died in a dependency array

The app shell's drawer had a contract printed in its own comment: it "closes on navigation, Escape, or backdrop tap". Escape was dead unless the account menu had been opened first, which is the kind of bug a user finds and a developer reproduces three times before believing it.

The keydown listener registered inside an effect that starts with an early return when the account menu is closed. The effect also reads `drawerOpen`, a reactive value, but the dependency array only knew about `menuOpen`. So opening the drawer re-rendered the component and never re-registered the listener. [React's useEffect reference](https://react.dev/reference/react/useEffect) states the rule this run's diagnosis hung on: "Every reactive value used by your Effect's code must be declared as a dependency." The same page explains the cost of guessing: "If you omit this argument, your Effect will re-run after every commit of the component," which is why leaving the array off is not a fix either. The shipped change registers the keydown listener while either overlay is open and closes the menu and drawer together, so the two states cannot disagree again.

## What red-first buys on a UI audit

Seven new tests came out of this pass: three for the drawer contract, four for the modal shell. Each one failed against the shipped component and passed against the fix, which is the entire definition of a regression test. The suite went from 92 tests across 15 files to 99 tests across 17 files, and I re-measured both numbers on the PR head this run: 17 test files on disk, 99 `it` blocks. All 65 audit cells came back zero overflow after both fixes landed.

There is an honest limit to the grid, and it is worth stating before someone borrows it. The grid reads geometry. It can prove nothing overflows and no control is dead, and it cannot tell you the bottom sheet looks wrong at 390 pixels. Aesthetics still needs eyes. What the grid replaces is the screenshot ritual, where a human scrolls five widths on a few pages and writes "looks fine" in a table.

The issue stays open until both parts merge, the [stacked kanban pass](https://github.com/webdevshayan/entityflow/pull/70) and the modal and drawer fix, and the grid re-runs on every PR that touches layout. The three-word bug report is now a 65-cell table where every cell is a measured zero. The next "the UI isn't responsive" gets answered with the table instead of a screenshot, and the next dead behavior gets a failing test before it gets an opinion.
