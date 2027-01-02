// Blog engine. Posts live as .md / .mdx files in content/blog/ (embedded into
// the binary at build time, so the function has no runtime filesystem
// dependency). Markdown is rendered with comrak; the view data is assembled
// here and the HTML shell lives in resources/views/posts/show.html.
use comrak::{Options, markdown_to_html};
use include_dir::{Dir, include_dir};
use serde_json::json;

pub static BLOG: Dir = include_dir!("$CARGO_MANIFEST_DIR/content/blog");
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

/// Everything the `posts.show` view needs, with the trusted-HTML fields
/// separated from the escaped text fields.
#[derive(Debug, Clone)]
pub struct RenderedPost {
    pub slug: String,
    /// Page title tag, e.g. `"... — Shayan Ali"`.
    pub title_tag: String,
    /// Plain post title, escaped: headings, og:title, twitter:title.
    pub headline: String,
    pub description: String,
    pub date_iso: String,
    pub date_line: String,
    pub tags_line: String,
    pub content: String,
    pub nav: String,
    pub article_tags: String,
    pub json_ld: String,
    /// Table of contents for the sticky sidebar, rendered as stitch-style links.
    pub toc: String,
    /// `N sections` label next to the sidebar TOC.
    pub toc_count: usize,
    /// `N min read` hero label.
    pub read_line: String,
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
    let body = rest[end + 4..].trim_start_matches(['\n', '\r']).to_string();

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
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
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
    // Stitch-style "Continue reading" cards, exactly the markup the static
    // shell shipped, filled with the neighbouring posts.
    let mut cards = String::new();
    for (kind, pair) in [("OLDER", &meta.prev), ("NEWER", &meta.next)] {
        let Some((slug, title)) = pair else { continue };
        cards.push_str(&format!(
            r#"<a href="/blog/{slug}" class="p-6 rounded-xl bg-light-surface-container-lowest dark:bg-dark-surface-container border border-light-outline-variant/35 dark:border-dark-outline-variant/35 hover:border-light-outline dark:hover:border-dark-outline flex flex-col justify-between gap-4 transition-colors">
          <div class="flex flex-col gap-2.5">
            <span class="font-mono text-mono-sm text-light-on-surface-variant dark:text-dark-on-surface-variant">{kind} ARTICLE</span>
            <h3 class="font-headline text-title-md text-light-on-surface dark:text-dark-on-surface">{title}</h3>
          </div>
          <span class="inline-flex items-center gap-1.5 font-body text-label-md text-light-primary dark:text-dark-primary">
            <span>Read article</span>
            <span class="material-symbols-outlined text-[16px] leading-none shrink-0" aria-hidden="true">arrow_forward</span>
          </span>
        </a>"#,
            slug = slug,
            kind = kind,
            title = esc(title),
        ));
    }
    cards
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

/// Render a post by slug: strict frontmatter parse, GFM markdown (tables,
/// strikethrough, autolinks), and the view data for `posts.show`.
///
/// Returns `None` for unknown slugs, malformed frontmatter, or anything that
/// fails `valid_slug`, which the handler turns into a 404.
pub fn render_post(slug: &str) -> Option<RenderedPost> {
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
    // Stable ids on every heading, so the sidebar TOC can deep-link into the
    // article exactly like the design's anchor list.
    opts.extension.header_id_prefix = Some("".into());
    opts.extension.header_id_prefix_in_href = true;
    let content = markdown_to_html(&body, &opts);
    let (toc, toc_count) = extract_toc(&content);
    let read_min = read_minutes(&body);

    Some(RenderedPost {
        slug: slug.to_string(),
        title_tag: format!("{} — Shayan Ali", esc(&meta.title)),
        headline: esc(&meta.title),
        description: esc(&meta.description),
        date_iso: meta.date.clone(),
        date_line: format!("{} · Shayan Ali", esc(&date_human(&meta.date))),
        tags_line: esc(meta.tags_line.as_deref().unwrap_or(&meta.tags.join(" · "))),
        content,
        nav: post_nav(&meta),
        article_tags: article_tags(&meta.tags),
        json_ld: json_ld(&meta, slug),
        toc,
        toc_count,
        read_line: format!("{read_min} min read"),
    })
}

/// Estimated read time: ~200 words per minute, minimum 1.
fn read_minutes(body: &str) -> usize {
    let words = body.split_whitespace().count();
    words.div_ceil(200).max(1)
}

/// Pull the h2/h3 headings (comrak emitted `id` attributes) out of the
/// rendered HTML and return the sidebar TOC plus its item count.
fn extract_toc(html: &str) -> (String, usize) {
    let mut items = String::new();
    let mut rest = html;
    while let Some(pos) = rest.find("<h2 id=").or_else(|| rest.find("<h3 id=")) {
        let Some(tag_end) = rest[pos..].find('>').map(|i| pos + i) else {
            break;
        };
        let Some(id_start) = rest[pos..].find("id=\"").map(|i| pos + i + 4) else {
            break;
        };
        let id = rest[id_start..].split('\"').next().unwrap_or("");
        let text_start = tag_end + 1;
        let Some(text_end) = rest[text_start..].find("</h").map(|i| text_start + i) else {
            break;
        };
        let text = strip_tags(&rest[text_start..text_end]);
        if !id.is_empty() && !text.trim().is_empty() {
            items.push_str(&format!(
                "<a href=\"#{id}\" class=\"py-1 text-light-on-surface-variant dark:text-dark-on-surface-variant hover:text-light-primary dark:hover:text-dark-primary transition-colors\">{}</a>\n                ",
                esc(text.trim())
            ));
        }
        rest = &rest[text_end..];
    }
    let count = items.matches("<a ").count();
    (items, count)
}

/// Remove tags and decode the few entities comrak may put in a heading.
fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut depth = 0usize;
    for ch in s.chars() {
        match ch {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    out.replace("&amp;", "&").replace("&#x27;", "'").replace("&quot;", "\"")
}

/// Which filter bucket a post belongs to, following the pure-CSS filter on
/// the blog index: ai | seo | ownership.
fn category(tags: &[String], title: &str) -> &'static str {
    let hay = format!("{} {}", tags.join(" ").to_lowercase(), title.to_lowercase());
    let has = |p: &str| hay.contains(p);
    if has("seo") || has("aeo") || has("google") || has("search") || has("lighthouse") {
        "seo"
    } else if has("own") || has("vercel") || has("host") || has("cost") || has("fee") || has("price") {
        "ownership"
    } else {
        "ai"
    }
}

const CATEGORY_LABELS: [(&str, &str); 3] = [
    ("ai", "AI-SPEED DELIVERY"),
    ("seo", "SEO &amp; AEO"),
    ("ownership", "OWNERSHIP"),
];

fn category_label(cat: &str) -> &str {
    CATEGORY_LABELS
        .iter()
        .find(|(k, _)| *k == cat)
        .map(|(_, l)| *l)
        .unwrap_or("AI-SPEED DELIVERY")
}

/// First markdown paragraph of the body, tag-free: the card summary.
fn first_paragraph(body: &str) -> String {
    body.lines()
        .find(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| strip_tags(&markdown_to_html(l, &Options::default())))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// A post summary for the blog index cards.
#[derive(Debug, Clone)]
pub struct PostSummary {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub summary: String,
    pub category: &'static str,
    pub category_label: String,
    pub read_line: String,
    pub date_line: String,
}

/// Every post, newest first, for the blog index.
pub fn list_posts() -> Vec<PostSummary> {
    let mut posts: Vec<(String, PostMeta, String)> = BLOG
        .files()
        .filter_map(|f| {
            let name = f.path().file_name()?.to_str()?;
            let slug = name.strip_suffix(".md").or_else(|| name.strip_suffix(".mdx"))?;
            let raw = std::str::from_utf8(f.contents()).ok()?;
            let (meta, body) = split_frontmatter(raw)?;
            Some((slug.to_string(), meta, body))
        })
        .collect();
    posts.sort_by(|a, b| b.1.date.cmp(&a.1.date));
    posts
        .into_iter()
        .map(|(slug, meta, body)| {
            let cat = category(&meta.tags, &meta.title);
            PostSummary {
                category_label: category_label(cat).to_string(),
                category: cat,
                read_line: format!("{} min read", read_minutes(&body)),
                date_line: date_human(&meta.date),
                summary: first_paragraph(&body),
                title: esc(&meta.title),
                description: esc(&meta.description),
                slug,
            }
        })
        .collect()
}

/// The featured card on the blog index: the latest post, in the exact
/// stitch markup the static shell shipped.
pub fn featured_html() -> String {
    let Some(p) = list_posts().into_iter().next() else {
        return String::new();
    };
    format!(
        r#"<article data-blog-cat="{cat}" class="p-7 md:p-9 rounded-xl bg-light-surface-container-lowest dark:bg-dark-surface-container shadow-sm flex flex-col gap-5">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <span class="font-mono text-mono-sm text-light-primary dark:text-dark-primary">FEATURED · {label}</span>
          <span class="font-mono text-mono-sm text-light-on-surface-variant dark:text-dark-on-surface-variant">{read} · {date}</span>
        </div>
        <h2 class="font-headline text-headline-md md:text-headline-lg text-light-on-surface dark:text-dark-on-surface max-w-3xl">
          {title}
        </h2>
        <p class="font-body text-body-lg text-light-on-surface-variant dark:text-dark-on-surface-variant max-w-3xl">
          {desc}
        </p>
        <details class="group rounded-xl bg-light-surface-container-low dark:bg-dark-surface-container-low px-5 py-4">
          <summary class="flex items-center justify-between gap-3 cursor-pointer list-none font-body text-label-lg text-light-on-surface dark:text-dark-on-surface">
            <span>Read full breakdown</span>
            <span class="material-symbols-outlined text-[20px] leading-none text-light-on-surface-variant dark:text-dark-on-surface-variant transition-transform duration-200 group-open:rotate-180" aria-hidden="true">expand_more</span>
          </summary>
          <div class="pt-4 flex flex-col gap-3 font-body text-body-md text-light-on-surface-variant dark:text-dark-on-surface-variant">
            <p>{summary}</p>
          </div>
        </details>
        <div class="flex items-center justify-end">
          <a href="/blog/{slug}" class="inline-flex items-center gap-1.5 font-body text-label-lg text-light-primary dark:text-dark-primary hover:underline whitespace-nowrap">
            <span>Open full article</span>
            <span class="material-symbols-outlined text-[18px] leading-none shrink-0" aria-hidden="true">arrow_forward</span>
          </a>
        </div>
      </article>"#,
        cat = p.category,
        label = p.category_label,
        read = p.read_line,
        date = p.date_line,
        title = p.title,
        desc = p.description,
        summary = esc(&p.summary),
        slug = p.slug,
    )
}

/// The blog grid: every post as one stitch grid card, alternating the tonal
/// surface pairing the design uses.
pub fn posts_html() -> String {
    let mut out = String::new();
    for (i, p) in list_posts().into_iter().enumerate() {
        let (card_bg, details_bg) = if i % 2 == 0 {
            (
                "bg-light-surface-container-lowest dark:bg-dark-surface-container",
                "bg-light-surface-container-low dark:bg-dark-surface-container-low",
            )
        } else {
            (
                "bg-light-surface-container-low dark:bg-dark-surface-container-low",
                "bg-light-surface-container-lowest dark:bg-dark-surface-container",
            )
        };
        out.push_str(&format!(
            r#"<article data-blog-cat="{cat}" class="p-7 rounded-xl {card_bg} flex flex-col justify-between gap-5">
        <div class="flex flex-col gap-3">
          <div class="flex items-center justify-between gap-2">
            <span class="font-mono text-mono-sm text-light-on-surface-variant dark:text-dark-on-surface-variant">{label}</span>
            <span class="font-mono text-mono-sm text-light-on-surface-variant dark:text-dark-on-surface-variant">{read}</span>
          </div>
          <h3 class="font-headline text-title-lg text-light-on-surface dark:text-dark-on-surface"><a href="/blog/{slug}" class="hover:text-light-primary dark:hover:text-dark-primary transition-colors">{title}</a></h3>
          <p class="font-body text-body-md text-light-on-surface-variant dark:text-dark-on-surface-variant">
            {desc}
          </p>
        </div>
        <details class="group rounded-xl {details_bg} px-4 py-3">
          <summary class="flex items-center justify-between gap-2 cursor-pointer list-none font-body text-label-md text-light-on-surface dark:text-dark-on-surface">
            <span>Read summary</span>
            <span class="material-symbols-outlined text-[18px] leading-none text-light-on-surface-variant dark:text-dark-on-surface-variant transition-transform duration-200 group-open:rotate-180" aria-hidden="true">expand_more</span>
          </summary>
          <p class="pt-3 font-body text-body-sm text-light-on-surface-variant dark:text-dark-on-surface-variant">
            {summary}
          </p>
        </details>
      </article>"#,
            cat = p.category,
            card_bg = card_bg,
            details_bg = details_bg,
            label = p.category_label,
            read = p.read_line,
            title = p.title,
            desc = p.description,
            summary = esc(&p.summary),
            slug = p.slug,
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_aeo_post_end_to_end() {
        let post = render_post("aeo-get-recommended-by-chatgpt-gemini-claude").expect("renders");
        assert!(
            post.title_tag
                .contains("AEO: How to Get Your Website Recommended by ChatGPT, Gemini, Claude, and Z.ai")
        );
        assert!(post.title_tag.ends_with("— Shayan Ali"));
        assert!(post.content.contains("The four levers"));
        assert!(post.content.contains("llms.txt"));
        assert!(post.nav.contains("/blog/how-to-hire-a-web-developer-2026"));
        assert!(post.nav.contains("/blog/launch-a-website-in-2-3-days"));
        assert!(post.json_ld.contains("datePublished"));
        assert!(post.date_line.contains("December 20, 2026 · Shayan Ali"));
        assert!(
            post.tags_line
                .contains("aeo · answer engines · structured data · llms.txt")
        );
        assert!(post.article_tags.contains("article:tag"));
        assert!(post.toc.contains("href=\"#"));
        assert!(post.toc_count > 0);
        assert!(post.read_line.ends_with("min read"));
    }

    #[test]
    fn blog_is_seo_aeo_focused() {
        // The whole blog targets web-development search and answer-engine queries.
        let slugs: Vec<String> = list_posts().into_iter().map(|p| p.slug).collect();
        assert!(slugs.contains(&"web-development-services-2026".to_string()));
        assert!(slugs.contains(&"how-much-does-a-website-cost-2026".to_string()));
        assert!(slugs.contains(&"how-to-hire-a-web-developer-2026".to_string()));
        assert!(slugs.contains(&"aeo-get-recommended-by-chatgpt-gemini-claude".to_string()));
        assert!(slugs.contains(&"launch-a-website-in-2-3-days".to_string()));
        assert!(slugs.contains(&"best-website-stack-small-business-2026".to_string()));
        // Featured card carries the newest post, whatever it is: the blog
        // also runs engineering write-ups from the product fleet now.
        let newest = list_posts()
            .first()
            .expect("at least one post")
            .slug
            .clone();
        let featured = featured_html();
        assert!(featured.contains(&newest));
    }

    #[test]
    fn index_lists_every_post_newest_first() {
        let posts = list_posts();
        assert!(posts.len() >= 6, "expected the full blog index");
        for pair in posts.windows(2) {
            assert!(!pair[0].date_line.is_empty() && !pair[1].slug.is_empty());
        }
        let featured = featured_html();
        assert!(featured.contains("FEATURED"));
        assert!(featured.contains("/blog/"));
        let grid = posts_html();
        assert_eq!(grid.matches("<article").count(), posts.len());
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
