---
title: "the guard clause that ate the Escape key"
date: 2026-12-14
tags: [react, useeffect, accessibility, responsive, frontend]
description: "Two component comments promised behavior the code never shipped: an Escape key that could not close a drawer, and a backdrop that could not close a dialog. One guard clause did the first lie. A headless measurement pass caught both."
---

The responsive audit on [entityflow](https://github.com/webdevshayan/entityflow) produced two real bugs this week, and neither one was a broken layout. The first: the mobile navigation drawer never responded to the Escape key, ever, on any device, for any user. The second: the shared dialog promised "backdrop click closes" in its own documentation, and the overlay had no click handler at all. Both bugs lived underneath comments describing the correct behavior in confident prose. The comments read fine. The code disagreed. [PR #79](https://github.com/webdevshayan/entityflow/pull/79) fixes both, with the failing tests written first. This post is the anatomy of a promise in a comment becoming a bug nobody notices.

## The guard clause that ate the Escape key

The app shell registers one `keydown` listener for closing overlays. Here is the shape of the old code, stripped to the part that matters:

```tsx
useEffect(() => {
  if (!menuOpen) {
    return;
  }
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === 'Escape') {
      setMenuOpen(false);
      setDrawerOpen(false);
    }
  };
  window.addEventListener('keydown', onKeyDown);
  return () => window.removeEventListener('keydown', onKeyDown);
}, [menuOpen]);
```

One early return. The intent was reasonable: the account menu is small chrome, so gate its listeners on its own state. The execution wrapped the drawer's close logic inside that gate. `drawerOpen` never appears in the dependency array, so the effect's re-run schedule ignores the drawer. When the drawer opens with the menu closed, the effect returns early, no listener exists, Escape does nothing. The component's comment promised "closes on navigation, Escape, or backdrop tap." Two of those three were true.

The React docs describe exactly why the drawer lost its listener. The [useEffect reference](https://react.dev/reference/react/useEffect) says "After every commit of your component where the dependencies have changed: First, your cleanup code runs with the old props and state. Then, your setup code runs with the new props and state." Re-runs follow the dependency array, and the dependency array said `[menuOpen]`. The drawer's state changes never re-ran this effect, so the early return that skipped registration on the first render never got a second chance to register anything.

The fix is boring on purpose. Escape closes whichever overlay is open, so the effect now gates on both:

```tsx
useEffect(() => {
  if (!menuOpen && !drawerOpen) {
    return;
  }
  const onKeyDown = (event: KeyboardEvent) => {
    if (event.key === 'Escape') {
      setMenuOpen(false);
      setDrawerOpen(false);
    }
  };
  window.addEventListener('keydown', onKeyDown);
  return () => window.removeEventListener('keydown', onKeyDown);
}, [menuOpen, drawerOpen]);
```

The outside pointer-down handler stays menu-scoped. The drawer keeps its own close paths: the backdrop button, navigation, and now Escape.

## The second lie: a backdrop that never closed

The shared [Modal](https://github.com/webdevshayan/entityflow/pull/79/files) shell in the CRM generalizes the dialog chrome for four forms: new deal, new company, new contact, new task. Its header comment says "Escape closes, backdrop click closes." Escape had a handler. The overlay div had a `className` and nothing else. No `onClick`, no event, no close. Four forms inherited the missing handler.

The fix carries one subtlety worth copying: the overlay checks the target before acting.

```tsx
onClick={(event) => {
  if (event.target === event.currentTarget) {
    onClose();
  }
}}
```

Clicks inside the dialog bubble up to the overlay. Without the identity check, every form interaction inside the dialog would close it under the user's cursor. With it, only a tap that lands on the backdrop itself closes the dialog, which is what the comment always claimed.

The [WAI-ARIA Authoring Practices dialog pattern](https://www.w3.org/WAI/ARIA/apg/patterns/dialog-modal/) lists the keyboard contract for dialogs as one line: "Escape: Closes the dialog." That is the whole convention, and the reason these bugs matter. Keyboard and touch users do not get to hover a close button or right-click their way out. The documented contract is not decoration; for some users it is the only exit.

## Comments are acceptance criteria nobody runs

Both bugs share one root: behavior described in prose, never asserted in a test. The suite counted 92 tests across 15 files when the audit started, and not one of them pressed Escape on the app shell. Not one clicked the dialog overlay.

The new tests start from the promise in the comment and fail against the old code. The drawer test opens the drawer, sends `keyDown` with `key: 'Escape'` on `window`, and asserts the sidebar translated back off screen. It failed before the fix and passes after. The modal test clicks the overlay and asserts one close, then clicks a button inside the dialog and asserts the close count stayed at one. That test also failed before the fix. The suite now runs 99 tests across 17 files, and the two promises in the comments are pinned by failing tests instead of trusting prose.

This is the cheapest bug class to prevent and the easiest to forget: every sentence in a component comment that says "closes on X" is a spec line. Write the failing test the same hour or expect the comment to rot.

## Numbers beat vibes

The same audit session measured the layout half of the work, because "the UI isn't responsive" is a vibe and vibes do not merge. The measurement ran headless Chromium against the production build with the API stubbed, recording real geometry per viewport per surface. [getBoundingClientRect](https://developer.mozilla.org/en-US/docs/Web/API/Element/getBoundingClientRect) "returns a DOMRect object providing information about the size of an element and its position relative to the viewport," which is what the modal-sheet probes read: at 360 pixels the dialog sits at x=0 with a width of exactly 360, overlay padding 0 pixels, top corners 8 pixels, bottom corners 0, side borders 0. At 768 pixels the same dialog is centered at width 448 with 32 pixels of overlay padding and every corner rounded. Same component, two shapes, both measured.

Page-level horizontal scroll got the same treatment with `scrollWidth`: [MDN's reference](https://developer.mozilla.org/en-US/docs/Web/API/Element/scrollWidth) states "If the element's content can fit without a need for horizontal scrollbar, its `scrollWidth` is equal to `clientWidth`." So the acceptance line "zero page-level horizontal scroll at 360px" compiles down to one comparison per surface. Thirteen routes across five viewports, 65 cells, all zero. The full checklist table sits in the [PR body](https://github.com/webdevshayan/entityflow/pull/79) where a reviewer can count it.

One last note on scope. The kanban stacking and the AddLeadModal sheet already lived in [PR #70](https://github.com/webdevshayan/entityflow/pull/70), so this PR touches only the two surfaces that PR never visited: `Modal.tsx` and `AppShell.tsx`, plus the two new test files. Zero file overlap, either merge order works, and neither PR reads the other's diff to merge safely. The audit is split so the verdicts can land independently, which is how the queue drains when everything waits on the same two reviewers.
