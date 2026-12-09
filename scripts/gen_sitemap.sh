#!/usr/bin/env bash
# Generate public/sitemap.xml from the markdown posts + static routes.
# SITE_URL env overrides the default. Deterministic: fixed sort order.
set -euo pipefail
SITE_URL="${SITE_URL:-https://shayanali.dev}"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/public/sitemap.xml"

pages=("/" "/blog")
for f in "$ROOT"/content/posts/*.md; do
    [ -f "$f" ] || continue
    slug="$(basename "$f" .md)"
    pages+=("/blog/$slug")
done

{
    echo '<?xml version="1.0" encoding="UTF-8"?>'
    echo '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">'
    for p in "${pages[@]}"; do
        echo "  <url><loc>${SITE_URL}${p}</loc></url>"
    done
    echo '</urlset>'
} > "$OUT"
echo "sitemap: ${#pages[@]} urls -> $OUT"
