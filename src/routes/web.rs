use laravel::prelude::*;

use crate::http::handlers::{assets, health, pages, posts};

/// Pages, the blog, and the application's own files, registered without a
/// middleware group: every route here is public, stateless, and read-only.
///
/// Views live under the embedded `site` namespace (see `src/app.rs`), so the
/// deployed binary carries its own templates and reads nothing from disk.
pub fn routes(route: &mut Router) {
    // Marketing pages: handlers render the same embedded views, and read the
    // visitor's `theme` cookie, so the server paints the saved theme before
    // any JavaScript runs.
    route.get("/", pages::home);
    route.get("/work", pages::work);
    route.get("/capabilities", pages::capabilities);
    route.get("/packages", pages::packages);
    route.get("/process", pages::process);
    route.get("/faq", pages::faq);
    route.get("/quote", pages::quote);

    // Blog index: the shell is a static view, the featured card and the post
    // grid come from the handler.
    route.get("/blog", posts::index);

    // Blog posts: markdown from content/blog, rendered into the shared shell.
    route.get("/blog/{slug}", posts::show);

    // The application's own files - favicon, OG images, the compiled
    // stylesheet, robots.txt, sitemap.xml, llms.txt, the Google verification
    // file, and the photo - served from the binary, so no request is ever
    // answered by a static file server. The allowlist lives in the handler.
    route.get("/favicon.png", assets::favicon);
    route.get("/apple-touch-icon.png", assets::apple_touch_icon);
    route.get("/logo.png", assets::logo);
    route.get("/og-light.jpg", assets::og_light);
    route.get("/og-dark.jpg", assets::og_dark);
    route.get("/assets/shayan.jpg", assets::shayan);
    route.get("/app.css", assets::app_css);
    route.get("/robots.txt", assets::robots_txt);
    route.get("/sitemap.xml", assets::sitemap_xml);
    route.get("/llms.txt", assets::llms_txt);
    route.get("/google975df48759d5ace6.html", assets::google_verification);

    // Health check, Laravel convention: GET /up answers 200 when the
    // application and its database are reachable, 500 otherwise.
    route.get("/up", health::handle);

    // Plain /health alias of /up for uptime checkers that expect the
    // conventional path: same handler, same answer.
    route.get("/health", health::handle);

    route.fallback(async || laravel::abort(404));
}
