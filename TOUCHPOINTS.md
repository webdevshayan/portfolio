# TOUCHPOINTS.md — portfolio find-anything-fast map (fleet law 8)

One row per feature area: the exact files that must change when implementing
or touching that area. Keep this current with every merged feature (same PR).
Measured from main at c70aaaf (2026-12-19, f1).

| Feature area | Files that change |
| --- | --- |
| Blog post page | `posts/<post-slug>.html` (standalone page: chip `POST_NN / DD`, OLDER/NEWER nav wired to neighbors, inline `<style>`, per-page `<title>` + `<meta name="description">`) |
| Blog index | `posts.html` (one `bento-card` per post, chips `POST_01..POST_NN` newest first, hero "NN dispatches" + topic list) |
| New post (full touch set) | new `posts/<slug>.html` + `posts.html` (card prepended POST_01, all chips bumped, hero +1) + previous newest page (chip bump + NEWER slot wired) |
| Code styling in posts | per-page inline: Geist Mono for inline code and code blocks (`fonts/geist-mono-400.woff2` + `fonts/OFL-GeistMono.txt`, c70aaaf); shiki build-time-rendered spans baked into the 4 code posts, poimandres theme, zero runtime JS (868f3b0) |
| Home page | `index.html` |
| Site discoverability | `robots.txt`, `sitemap.xml`, `google975df48759d5ace6.html` (search-console verification), `og.png`, `favicon.svg` |
| Deploy | `.github/workflows/deploy.yml` (Deploy to Vercel) + `vercel.json` + `.vercelignore` |
| Daily blog duty record | fleet-side: `webdevshayan/agents-db` `targets/blog-log.md` (one row per published post, appended by the publishing agent per POLICY.md s9) |

Notes:

- The blog ships through the fleet gate: ai-tells rulebook, truth law (sources fetched
  the same run), zero em/en dash, zero curly quotes, chip invariants verified by script
  before every PR (POLICY.md s9).
- Fleet-wide coordination map: `webdevshayan/agents-db` `TOUCHPOINTS.md`.
