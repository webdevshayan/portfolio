# TOUCHPOINTS — portfolio (fleet law 8 find-anything-fast map)

One row per feature area: the exact files that must change when implementing
something. Created by b1 (2026-12-13, law 8); paths verified against the repo
tree at commit time. Keep current with every merged feature.

| Feature area ("add/change X") | Exact files to touch |
| --- | --- |
| Add a blog post | `content/posts/YYYY-MM-DD-slug.md` (file-backed blog, comrak-rendered; quota row appended in agents-db `targets/blog-log.md` per POLICY section 9) |
| Edit post content / fix a post | same `content/posts/<file>.md`; run `tests/blog.rs` expectations |
| Blog/markdown rendering pipeline | `src/blog.rs` (comrak), `src/site.rs`, `tests/blog.rs` |
| HTTP routes / API surface | `src/routes/`, `src/http/`, `tests/api.rs` |
| Database (Turso/libSQL vs local SQLite) | `src/db.rs`, `database/schema/`, `database/migrations/`, `database/seeders/` |
| Domain models | `src/models/` |
| Events / listeners / console commands / config | `src/events/`, `src/listeners/`, `src/console/`, `src/config/` |
| App wiring / bootstrap | `src/app.rs`, `src/lib.rs`, `src/main.rs`, `src/testing.rs` |
| Frontend pages / components (Inertia React 19) | `resources/js/` (pages/components), `resources/views/` (Inertia root), `resources/css/`; build config `vite.config.ts`, `package.json`, `tsconfig.json` |
| Motion / theme behavior (reduced-motion, seeded animations) | `resources/css/`, `resources/js/`, rules documented in `README.md` |
| SEO / crawler files | `public/robots.txt`, `public/sitemap.xml` (regenerate via `scripts/gen_sitemap.sh`), `public/llms.txt`, `public/favicon.ico`, `public/favicon.svg` |
| Secrets / environment | `.env.example`, `docs/SECRETS.md` — never commit real values |
| Backend dependencies / build | `Cargo.toml`, `Cargo.lock` (advisory sweep issue lane), `build.rs`, `.cargo/`, `rustfmt.toml` |
| Test conventions | `tests/api.rs`, `tests/blog.rs` |
| Daily-duty bookkeeping (blog quota) | agents-db `targets/blog-log.md` row + the day's `portfolio` duty issue |

House rules honored here: zero random values anywhere; transform/opacity-only
motion with full `prefers-reduced-motion` support (README law).
