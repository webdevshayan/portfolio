use http::HeaderMap;
use laravel::prelude::*;
use laravel::routing::Params;
use laravel::view::{Html, View};

use crate::blog;
use crate::http::handlers::pages;

/// Blog index: the stitch shell stays static, the featured card and the post
/// grid are built here from the real posts (newest first) and injected as
/// trusted HTML.
pub async fn index(headers: HeaderMap) -> laravel::Result<View> {
    Ok(view("site::pages.blog", data! { theme => pages::theme(&headers) })
        .with_html("featured_html", Html::raw(blog::featured_html()))
        .with_html("posts_html", Html::raw(blog::posts_html())))
}

/// Render a blog post by slug: markdown from `content/blog` is rendered with
/// comrak and poured into the `posts.show` view, so the page stays
/// pixel-identical to the static shell it replaced.
///
/// Unknown or malformed slugs answer 404, including anything that smells like
/// a path traversal.
pub async fn show(Params(slug): Params<String>, headers: HeaderMap) -> laravel::Result<View> {
    let Some(post) = blog::render_post(&slug) else {
        return Err(laravel::abort(404));
    };

    Ok(view(
        "site::posts.show",
        data! {
            theme => pages::theme(&headers),
            title_tag => post.title_tag,
            headline => post.headline,
            description => post.description,
            slug => post.slug,
            date_iso => post.date_iso,
            date_line => post.date_line,
            tags_line => post.tags_line,
            read_line => post.read_line,
            toc_count => post.toc_count,
        },
    )
    // Markdown output, sidebar TOC, navigation cards, JSON-LD, and the article
    // tag metas are trusted HTML built here in the handler; every other value
    // the view renders is HTML-escaped automatically.
    .with_html("json_ld", Html::raw(post.json_ld))
    .with_html("article_tags", Html::raw(post.article_tags))
    .with_html("content", Html::raw(post.content))
    .with_html("toc", Html::raw(post.toc))
    .with_html("post_nav", Html::raw(post.nav)))
}
