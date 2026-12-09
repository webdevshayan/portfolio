//! File-backed blog: front matter parsing, markdown rendering, summaries.
//!
//! Posts live in `content/posts/YYYY-MM-DD-slug.md` with a small front matter
//! block (title, date, tags, description). The directory is the source of
//! truth; there is no database table and no random ordering, so builds are
//! deterministic.

use comrak::{Options, markdown_to_html};
use serde::Serialize;
use std::path::Path;

const POSTS_DIR: &str = "content/posts";

#[derive(Serialize)]
pub struct PostSummary {
    pub slug: String,
    pub title: String,
    pub date: String,
    pub description: String,
    pub tags: Vec<String>,
}

#[derive(Serialize)]
pub struct Post {
    pub slug: String,
    pub title: String,
    pub date: String,
    pub description: String,
    pub tags: Vec<String>,
    pub html: String,
}

struct FrontMatter {
    title: String,
    date: String,
    description: String,
    tags: Vec<String>,
}

/// Only lowercase letters, digits and dashes: no traversal, no funny paths.
fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 128
        && slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn parse_front_matter(raw: &str) -> Option<(FrontMatter, String)> {
    let rest = raw.strip_prefix("---\n")?;
    let (block, body) = rest.split_once("\n---\n")?;

    let mut title = String::new();
    let mut date = String::new();
    let mut description = String::new();
    let mut tags: Vec<String> = Vec::new();

    for line in block.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim().to_string();
        match key.trim() {
            "title" => title = value,
            "date" => date = value,
            "description" => description = value,
            "tags" => {
                let inner = value.trim_start_matches('[').trim_end_matches(']');
                tags = inner
                    .split(',')
                    .map(|t| t.trim().to_string())
                    .filter(|t| !t.is_empty())
                    .collect();
            }
            _ => {}
        }
    }

    if title.is_empty() || date.is_empty() {
        return None;
    }

    Some((
        FrontMatter {
            title,
            date,
            description,
            tags,
        },
        body.trim_start().to_string(),
    ))
}

fn slug_from_path(path: &Path) -> Option<String> {
    path.file_stem()?.to_str().map(|s| s.to_string())
}

/// All summaries, newest first. Same-day posts break the tie by slug, so the
/// order is stable regardless of filesystem or locale.
pub async fn summaries() -> Vec<PostSummary> {
    let mut posts: Vec<PostSummary> = Vec::new();
    let Ok(mut entries) = tokio::fs::read_dir(POSTS_DIR).await else {
        return posts;
    };

    while let Ok(Some(entry)) = entries.next_entry().await {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let Some(slug) = slug_from_path(&path) else {
            continue;
        };
        if !valid_slug(&slug) {
            continue;
        }
        let Ok(raw) = tokio::fs::read_to_string(&path).await else {
            continue;
        };
        let Some((fm, _)) = parse_front_matter(&raw) else {
            continue;
        };
        posts.push(PostSummary {
            slug,
            title: fm.title,
            date: fm.date,
            description: fm.description,
            tags: fm.tags,
        });
    }

    posts.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| b.slug.cmp(&a.slug)));
    posts
}

/// One rendered post, or None when the slug is unknown or unsafe.
pub async fn find(slug: &str) -> Option<Post> {
    if !valid_slug(slug) {
        return None;
    }
    let path = Path::new(POSTS_DIR).join(format!("{slug}.md"));
    let raw = tokio::fs::read_to_string(path).await.ok()?;
    let (fm, body) = parse_front_matter(&raw)?;

    let mut options = Options::default();
    options.extension.strikethrough = true;
    options.extension.table = true;
    options.extension.autolink = true;
    let html = markdown_to_html(&body, &options);

    Some(Post {
        slug: slug.to_string(),
        title: fm.title,
        date: fm.date,
        description: fm.description,
        tags: fm.tags,
        html,
    })
}
