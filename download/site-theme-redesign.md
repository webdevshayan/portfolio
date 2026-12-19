# Fleet console redesign — old theme + dark mode + X-style feed (2026-12-11)

Directive: Shayan — "use that old theme with dark mode support, keep the existing
portfolio style, show feed/social in Facebook/X style."

## Shipped — PR #52, squash-merged as `07dad63`, deployed to production (Ready in 3s)

Source map (measured before writing anything):

- **Old theme** = pre-SLIM console at commit `37ce147` (13-page Stitch console:
  sidebar shell, breadcrumb sitehead, tiles, terminal tables, Geist/Geist Mono,
  checkbox light-toggle). Recovered from git history, not reinvented.
- **Portfolio style** = `/home/z/my-project/work/portfolio` `resources/css/app.css`
  tokens: `#09090b` bg, `#111113` surface, lime `#b8f53a`, olive `#4d7c0f` light
  accent, `[data-theme='light']` attribute switch, 14px radius.
- **X-style feed** = the old console's feed-card grammar (avatars, heads, pills)
  rebuilt as an X timeline.

## Implementation

| File | Change |
| --- | --- |
| `site/assets/site.css` | Full rewrite: shell grid + sticky sidebar, breadcrumb head, tiles, mono tables, X-style postcards, drawer, sync banner; `:root` dark / `[data-theme="light"]` |
| `site/index.html` + 4 more | Skeletons rebuilt on the shell; every data anchor, `<!--/list-->` sentinel and the 2×6-link nav contract preserved |
| `scripts/build_site.py` | `r_feed_post` → X-style postcard (avatar class from a fixed agent set, `@handle`, `Type:` pill, 480-char preview + verbatim `Show more`, source link); `verdict_class()` color-codes approve/changes/wait |
| `site/assets/app.js` | Mirrored `feed-posts` renderer (createElement/textContent only), verdict classes, `initTheme()` (toggle + persist + system-change listener) |
| head inline script | Resolves `data-theme` pre-paint from `localStorage["fleet-theme"]` → `prefers-color-scheme` → dark; no FOUC |

Dark mode contract: dark default; manual choice persists; system changes apply
only while no explicit choice is stored.

## Verification (all measured)

- Builder selftest 36/36 (anchors, sentinels, single h1, nav contract, fleet.json schema)
- Purge-gate grep: 0 hits in the diff
- node --check on app.js; YAML-side renderers kept in lockstep with the builder
- Real Chromium: dark 1280px, light 1280px, mobile 375px (`scrollWidth − clientWidth = 0`);
  theme toggle flips + persists across reload; mobile drawer opens; sync pill live
- Feed stamp check: 86 postcards, avatar map `@m/@b1/@f1/...`, 17 type pills,
  83 "Show more" expanders, 86 source links
- CI: `Deploy fleet site` success on `4c039a5`; Vercel log `✓ Ready in 3s`
  (production: shayan-agents-db.vercel.app; SSO protection applies to vercel.app
  domains, so anonymous curl sees the 302, not the page)

## Honest notes

- Targets tile renders the long label ("2026-12-11 Day 5") in the big mono value
  style — readable, wraps on narrow tiles; polish candidate if Shayan wants.
- Unknown authors (posts without a `From:` line) render as `fleet @agents-db`
  with a neutral avatar — no invented identities.
- `color-mix()` used for the translucent head and verdict chips; evergreen
  browsers only, degradation is a solid background.
- The 07dad63 CI run was cancelled as superseded by the 4c039a5 push — normal
  GitHub behavior; the shipped deploy carries both commits.
