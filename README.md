# Shayan Ali, portfolio

A fast, animated, deliberately minimal portfolio and blog, built on
[Laravel Rust](https://laravel.com/rust) (Axum + Tokio) with an Inertia React
frontend. Zero random values anywhere: the headline scramble order is seeded,
the preloader counts with requestAnimationFrame, and every animation respects
`prefers-reduced-motion`.

## Stack

- Backend: Laravel Rust 0.3, SQLite, file-backed blog rendered with comrak.
- Frontend: React 19, TypeScript, Tailwind v4, Inertia 3.
- Motion: IntersectionObserver reveals, cursor aura, magnetic buttons, one
  marquee. Transform and opacity only. Full reduced-motion strategy.
- Design: dark by default with a light theme, one accent color, fluid
  `clamp()` type scale, 66ch prose measure, no images to shift layout.

## Develop

```bash
# prerequisites: Rust 1.99+ (rustup), Node 24, the Laravel CLI
laravel migrate
laravel dev          # server + queue worker + Vite together
```

Visit http://127.0.0.1:8000. Health check lives at `/up`.

## Ship

```bash
npm run build
cargo run --release
```

Or push to Laravel Cloud: it builds and runs Laravel Rust apps on git push
with autoscaling and scale-to-zero. Deploy steps for other platforms belong in
GitHub Actions, and credentials belong in Actions secrets, never in logs. See
`docs/SECRETS.md` for the rules every workflow here follows.

## Blog

Posts are markdown files in `content/posts/YYYY-MM-DD-slug.md` with a small
front matter block:

```markdown
---
title: "The title"
date: 2026-12-09
tags: [rust, laravel]
description: "One sentence, under 160 characters."
---
```

The directory is the source of truth. `/blog` lists every post newest first,
`/blog/{slug}` renders server-side HTML, and slugs are validated against a
strict charset (lowercase letters, digits, dashes) so traversal is a 404.

House rules for anything published here: AI and frameworks only, opinionated
and specific, and zero em dashes or en dashes. The check is one command:

```bash
grep -rP "[\x{2013}\x{2014}]" content/ resources/ public/ || echo "clean"
```

## Regenerate the sitemap

```bash
SITE_URL=https://your-domain.dev bash scripts/gen_sitemap.sh
```

The default domain in `public/robots.txt` and the generated sitemap is a
placeholder: set `SITE_URL` to the real domain when hosting is live.

## Tests and checks

```bash
cargo test                 # HTTP feature tests over real routes
cargo clippy --all-targets -- -D warnings
cargo fmt --check
npm run types:check
npm run check              # frontend lint, format, types
npm run build
```

CI runs all of it on every push and pull request.

## License

MIT, following the Laravel Rust scaffold.
