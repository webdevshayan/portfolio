# Shayan Ali, portfolio

A fast, animated, deliberately minimal portfolio and blog, built on
[Laravel Rust](https://laravel.com/rust) (Axum + Tokio) with an Inertia React
frontend. Zero random values anywhere: the headline scramble order is seeded,
the preloader counts with requestAnimationFrame, and every animation respects
`prefers-reduced-motion`.

## Stack

- Backend: Laravel Rust 0.3, SQLite, file-backed blog rendered with comrak.
- Data plane: Turso (libSQL) when `TURSO_DATABASE_URL` is set, the local
  SQLite file otherwise. See [Database](#database).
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

## Database

The application data plane (`src/db.rs`) picks its backend from the
environment, with the same env vars the Turso CLI exports:

```ini
TURSO_DATABASE_URL=libsql://portfolio-shayan.turso.io
TURSO_AUTH_TOKEN=token-from-turso-db-tokens-create
```

- Both variables set: queries run against Turso over HTTPS. The token is
  optional only for a local `turso dev` server (`http://127.0.0.1:8080`).
- Either variable missing or empty: queries fall back to the SQLite file from
  `DATABASE_URL`, or `storage/app/database.sqlite` when that is unset too.
  Nothing else changes; no code difference between the two modes.

New-engine `turso://` databases are rejected with a clear error because the
`libsql` client cannot open them; point `TURSO_DATABASE_URL` at a libSQL
database instead.

One boundary to know: Laravel Rust 0.3 ships drivers for local SQLite, MySQL,
and PostgreSQL only, so the framework's own services (sessions, cache, queue)
always run on the local SQLite connection configured in `src/config/database.rs`.
Turso serves the application's own tables; when the framework grows a libSQL
driver, `DB_CONNECTION` flips the whole app over in one line.

Use `app::db` wherever application tables are needed. One async API, two
backends: writes return affected rows, reads return rows of `app::db::Value`.

```rust
use app::db::{self, Value};

let affected = db::execute(
    "INSERT INTO messages (body) VALUES (?)",
    &[Value::text("hi")],
).await?;

let rows = db::query("SELECT id, body FROM messages", &[]).await?;
```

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
