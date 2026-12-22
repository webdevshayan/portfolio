// Blog engine. Posts live as .md / .mdx files in content/blog/ (embedded into
// the binary at build time, so the function has no runtime filesystem
// dependency). Markdown is rendered with comrak and poured into the exact
// page shell the static posts used, so the UI is pixel-identical.
use comrak::{markdown_to_html, Options};
use include_dir::{include_dir, Dir};
use serde_json::json;
use vercel_runtime::{Error, Response, ResponseBody};

pub static BLOG: Dir = include_dir!("$CARGO_MANIFEST_DIR/content/blog");
const TEMPLATE: &str = include_str!("../templates/post.html");
const SITE: &str = "https://webdevshayan.vercel.app";

#[derive(Debug, Clone)]
pub struct PostMeta {
    pub title: String,
    pub description: String,
    pub date: String,
    pub tags: Vec<String>,
    pub tags_line: Option<String>,
    pub prev: Option<(String, String)>,
    pub next: Option<(String, String)>,
}

pub fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 100
        && slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

fn unquote(v: &str) -> String {
    serde_json::from_str::<String>(v).unwrap_or_else(|_| v.trim().to_string())
}

/// Strict frontmatter parser for the format this repo generates:
/// `key: "json-string"` lines, `tags` as a JSON array, closed by `---`.
pub fn split_frontmatter(raw: &str) -> Option<(PostMeta, String)> {
    let rest = raw.strip_prefix("---\n")?;
    let end = rest.find("\n---")?;
    let fm = &rest[..end];
    let body = rest[end + 4..]
        .trim_start_matches(['\n', '\r'])
        .to_string();

    let (mut title, mut description, mut date) = (None, None, None);
    let mut tags: Vec<String> = Vec::new();
    let mut tags_line: Option<String> = None;
    let (mut prev_slug, mut prev_title, mut next_slug, mut next_title) = (None, None, None, None);

    for line in fm.lines() {
        let Some((k, v)) = line.split_once(": ") else { continue };
        match k {
            "title" => title = Some(unquote(v)),
            "description" => description = Some(unquote(v)),
            "date" => date = Some(unquote(v)),
            "tags" => tags = serde_json::from_str::<Vec<String>>(v).unwrap_or_default(),
            "tags_line" => tags_line = Some(unquote(v)),
            "prev_slug" => prev_slug = Some(unquote(v)),
            "prev_title" => prev_title = Some(unquote(v)),
            "next_slug" => next_slug = Some(unquote(v)),
            "next_title" => next_title = Some(unquote(v)),
            _ => {}
        }
    }

    Some((
        PostMeta {
            title: title?,
            description: description?,
            date: date?,
            tags,
            tags_line,
            prev: prev_slug.zip(prev_title),
            next: next_slug.zip(next_title),
        },
        body,
    ))
}

pub fn date_human(iso: &str) -> String {
    let p: Vec<&str> = iso.split('-').collect();
    if p.len() != 3 {
        return iso.to_string();
    }
    const MONTHS: [&str; 12] = [
        "January", "February", "March", "April", "May", "June", "July",
        "August", "September", "October", "November", "December",
    ];
    match (p[0].parse::<u32>(), p[1].parse::<u32>(), p[2].parse::<u32>()) {
        (Ok(y), Ok(m), Ok(d)) if (1..=12).contains(&m) && (1..=31).contains(&d) => {
            format!("{} {}, {}", MONTHS[(m - 1) as usize], d, y)
        }
        _ => iso.to_string(),
    }
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            _ => o.push(c),
        }
    }
    o
}

fn post_nav(meta: &PostMeta) -> String {
    let mut cards = String::new();
    if let Some((slug, title)) = &meta.prev {
        cards.push_str(&format!(
            "<a href=\"/blog/{slug}\" class=\"bento-card p-5 sm:p-7 min-w-0 group\"><div class=\"font-mono text-xs text-muted mb-3\">Older</div><div class=\"font-display font-bold text-base sm:text-lg text-ink group-hover:text-accent transition-colors\">\"{}\"</div></a>",
            esc(title)
        ));
    }
    if let Some((slug, title)) = &meta.next {
        cards.push_str(&format!(
            "<a href=\"/blog/{slug}\" class=\"bento-card p-5 sm:p-7 min-w-0 group sm:text-right\"><div class=\"font-mono text-xs text-muted mb-3\">Newer</div><div class=\"font-display font-bold text-base sm:text-lg text-ink group-hover:text-accent transition-colors\">\"{}\"</div></a>",
            esc(title)
        ));
    }
    format!(
        "<div class=\"grid grid-cols-1 sm:grid-cols-2 gap-5 sm:gap-6 mt-12 pt-8 border-t border-line\">{cards}</div>"
    )
}

fn article_tags(tags: &[String]) -> String {
    tags.iter()
        .map(|t| format!("<meta property=\"article:tag\" content=\"{}\">", esc(t)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn json_ld(meta: &PostMeta, slug: &str) -> String {
    let url = format!("{SITE}/blog/{slug}");
    let person = json!({
        "@context": "https://schema.org",
        "@type": "Person",
        "name": "Shayan Ali",
        "url": SITE,
        "jobTitle": "Full-stack developer and Claude Code specialist",
        "description": "Shayan Ali builds AI-native web applications and runs a multi-agent coding fleet that ships review-gated, measured code.",
        "email": "mailto:webdevshayan@gmail.com",
        "sameAs": ["https://github.com/webdevshayan"],
        "knowsAbout": ["TypeScript", "React", "Next.js", "Go", "Claude Code", "AI agents", "CI/CD"]
    });
    let posting = json!({
        "@context": "https://schema.org",
        "@type": "BlogPosting",
        "headline": meta.title,
        "description": meta.description,
        "datePublished": meta.date,
        "dateModified": meta.date,
        "inLanguage": "en",
        "author": { "@type": "Person", "name": "Shayan Ali", "url": SITE },
        "publisher": { "@type": "Person", "name": "Shayan Ali" },
        "mainEntityOfPage": url,
        "image": format!("{SITE}/og-light.jpg"),
        "keywords": meta.tags
    });
    let crumbs = json!({
        "@context": "https://schema.org",
        "@type": "BreadcrumbList",
        "itemListElement": [
            { "@type": "ListItem", "position": 1, "name": "Home", "item": SITE },
            { "@type": "ListItem", "position": 2, "name": "Blog", "item": format!("{SITE}/blog") },
            { "@type": "ListItem", "position": 3, "name": meta.title, "item": url }
        ]
    });
    format!("[{},{},{}]", person, posting, crumbs)
}

/// Render a post by slug. Markdown -> HTML (GFM tables, strikethrough,
/// autolinks) -> the shared post shell.
pub fn render_post(slug: &str) -> Option<String> {
    if !valid_slug(slug) {
        return None;
    }
    let file = BLOG
        .get_file(format!("{slug}.md"))
        .or_else(|| BLOG.get_file(format!("{slug}.mdx")))?;
    let raw = std::str::from_utf8(file.contents()).ok()?;
    let (meta, body) = split_frontmatter(raw)?;

    let mut opts = Options::default();
    opts.extension.table = true;
    opts.extension.strikethrough = true;
    opts.extension.autolink = true;
    let content = markdown_to_html(&body, &opts);

    let html = TEMPLATE
        .replace("{{TITLE_TAG}}", &format!("{} — Shayan Ali", esc(&meta.title)))
        .replace("{{DESCRIPTION}}", &esc(&meta.description))
        .replace("{{HEADLINE}}", &esc(&meta.title))
        .replace("{{SLUG}}", slug)
        .replace("{{DATE_ISO}}", &meta.date)
        .replace("{{ARTICLE_TAGS}}", &article_tags(&meta.tags))
        .replace("{{JSON_LD}}", &json_ld(&meta, slug))
        .replace(
            "{{DATE_LINE}}",
            &format!("{} · Shayan Ali", esc(&date_human(&meta.date))),
        )
        .replace(
            "{{TAGS_LINE}}",
            &esc(
                meta.tags_line
                    .as_deref()
                    .unwrap_or(&meta.tags.join(" · ")),
            ),
        )
        .replace("{{POST_NAV}}", &post_nav(&meta))
        // content last: it is the only value that could theoretically
        // contain another placeholder-looking token
        .replace("{{CONTENT}}", &content);
    Some(html)
}

pub fn handle(slug: Option<&str>) -> Result<Response<ResponseBody>, Error> {
    match slug.and_then(render_post) {
        Some(html) => Ok(Response::builder()
            .status(200u16)
            .header("Content-Type", "text/html; charset=utf-8")
            .body(ResponseBody::from(html))?),
        None => Ok(Response::builder()
            .status(404u16)
            .header("Content-Type", "text/plain; charset=utf-8")
            .body(ResponseBody::from("Not found"))?),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_laravel_post_end_to_end() {
        let html = render_post("laravel-rust-monolith-compiler").expect("renders");
        assert!(html.contains("Laravel Rust: the monolith just got a compiler"));
        assert!(html.contains("<h2>What the compiler actually buys you</h2>"));
        assert!(html.contains("<code>Post::votes.gt(100)</code>"));
        assert!(html.contains("/blog/bun-audit-red-herring"));
        assert!(html.contains("/blog/cap-per-request-llm-fanout"));
        assert!(html.contains("datePublished"));
        assert!(html.contains("December 9, 2026 · Shayan Ali"));
        assert!(html.contains("rust · laravel · frameworks · backend"));
        assert!(!html.contains("{{"), "no placeholder may survive");
    }

    #[test]
    fn unknown_slug_is_none() {
        assert!(render_post("does-not-exist").is_none());
    }

    #[test]
    fn path_traversal_is_rejected() {
        assert!(render_post("..%2Fetc%2Fpasswd").is_none());
        assert!(render_post(".../etc/passwd").is_none());
    }

    #[test]
    fn date_formats_human() {
        assert_eq!(date_human("2026-12-09"), "December 9, 2026");
        assert_eq!(date_human("garbage"), "garbage");
    }

    #[test]
    fn frontmatter_is_strict() {
        let md = "---\ntitle: \"T\"\ndescription: \"D\"\ndate: \"2026-01-02\"\ntags: [\"a\",\"b\"]\ntags_line: \"b · a · extra\"\nprev_slug: \"p\"\nprev_title: \"P\"\n---\n\nbody here\n";
        let (meta, body) = split_frontmatter(md).expect("parses");
        assert_eq!(meta.title, "T");
        assert_eq!(meta.tags.len(), 2);
        assert_eq!(meta.tags_line.as_deref(), Some("b · a · extra"));
        assert_eq!(meta.prev, Some(("p".into(), "P".into())));
        assert!(meta.next.is_none());
        assert_eq!(body, "body here\n");
    }
}
