# TOUCHPOINTS.md — portfolio find-anything-fast map (fleet law 8)

One row per feature area: the exact files that must change when implementing
or touching that area. Keep this current with every merged feature (same PR).

| Feature area | Files that change |
| --- | --- |
| Blog post | `content/posts/YYYY-MM-DD-<slug>.md` (front matter: title, date, tags, description) |
| Blog index / listing | rendered from `content/posts/` by the app (no manual index edit) |
| Portfolio pages | Laravel app views + routes (`routes/`, app view dirs) |
| Profile README | `README.md` (Shayan personal surface; agent-m owns direct pushes) |
| CI | `.github/workflows/ci.yml` |
| Daily duty scheduler | `.github/workflows/daily-queue.yml` (opens the daily duty issue, POLICY section 9) |
| Dependencies / manifest | `composer.json` (Laravel + Rust per laravel.com/rust pick), `package.json` if frontend assets |

Notes:
- Blog posts follow POLICY section 9: AI and frameworks only, Theo/Primeagen
  voice, truth law (every checkable claim carries an inline primary source
  fetched the same run), zero em/en dash, 700-1100 words, ai-tells pass.
- Daily quota log lives in agents-db `targets/blog-log.md`.
