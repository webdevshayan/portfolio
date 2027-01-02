# Shayan Ali — Portfolio, on Laravel Rust

The portfolio as a [Laravel Rust](https://laravel.com/rust) application
(`laravel new --rust` shape: routes in `src/routes`, handlers in
`src/http/handlers`, server-rendered [minijinja](https://laravel.com/rust/docs/views)
views embedded from `resources/views`). One Rust server owns **every**
request on Vercel: there are no static files in the deployment at all —
pages, the blog, the quote API, and files like the favicon and OG images
are all served by the application, straight out of the compiled binary.
The serverless bundle is the binary alone.

## Layout

| Path | What it is |
| --- | --- |
| `src/routes/web.rs` | Marketing pages, blog, `/up`, fallback |
| `src/routes/api.rs` | `POST /api/quote` (stateless, no CSRF, works without JavaScript) |
| `src/http/handlers/` | Thin handlers: pages' blog engine glue, quote store, health |
| `src/blog.rs` | Blog engine: `.md` posts from `content/blog/`, comrak GFM, TOC, read time |
| `src/quote.rs` | Quote form validation core (allowlists mirror the UI exactly) |
| `src/db.rs` | Turso (libSQL) over HTTP in production, embedded SQLite in development |
| `resources/views/` | The pages — pixel-identical to the original design, embedded into the binary at build time (`laravel::embed!`) |
| `public/` | Files served from the binary by the allowlist handler: favicon, OG images, `robots.txt`, `sitemap.xml`, `llms.txt`, Google verification, photo |
| `content/blog/` | Blog posts as `.md` files |
| `.agents/skills/` | Framework guides bundled with Laravel Rust |

## Environment

Copy `.env.example` to `.env` for local development:

- **Production** — `TURSO_DATABASE_URL` + `TURSO_AUTH_TOKEN` (libSQL over HTTP).
  Both must be set as Vercel project environment variables for quote
  submissions to persist durably; the Hrana-over-HTTP client accepts
  `libsql://` URLs and translates them to `https://` automatically. Without
  them, quote submissions fail closed: the form answers with its error
  redirect and nothing is stored.
- **Development** — neither set, plus `QUOTE_LOCAL_FILE=1` to explicitly opt
  in: an append-only JSONL store at `DEV_DATABASE_PATH` (default
  `data/dev.db`). When that path is not writable — e.g. on a serverless
  filesystem — the store falls back to `/tmp/portfolio-quotes.jsonl`, which
  survives only the instance lifetime. Without the `QUOTE_LOCAL_FILE=1`
  opt-in there is no store and submissions fail closed.

## Run locally

```shell
cargo run --release
# http://127.0.0.1:8000
```

## Test

```shell
cargo test
```

Feature tests drive the real router: every page, the public files, the blog
end-to-end, and the full quote-form contract (valid submission persists,
forged subject is rejected).

## Deploy

Push to `main`. GitHub Actions builds with Vercel's Rust runtime and deploys
a prebuilt production bundle; `vercel.json` carries environment defaults,
security headers, and the `/posts` → `/blog` redirects. The Vercel build
cross-compiles with `cargo zigbuild`, which the workflow installs first.

## Author

Shayan Ali (webdevshayan@gmail.com)

## Live

https://webdevshayan.vercel.app

## Behind the code

This project is built AI-assisted, and the git history shows it: some commits were written by coding agents working from a task plan, and the issue tracker mixes agent-opened plan items with human review findings. What stays human: the direction, the tradeoffs, and the sign-off on what ships. Measured performance evidence lives in docs/perf-2027-01-02.json rather than unmeasured claims.

## License

MIT
