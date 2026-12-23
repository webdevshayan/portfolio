use laravel::prelude::*;

use crate::http::handlers::{assets, health, posts};

/// Pages, the blog, and the application's own files, registered without a
/// middleware group: every route here is public, stateless, and read-only.
///
/// Views live under the embedded `site` namespace (see `src/app.rs`), so the
/// deployed binary carries its own templates and reads nothing from disk.
pub fn routes(route: &mut Router) {
    // Marketing pages: static views, registered directly on the route.
    route.view("/", "site::pages.home");
    route.view("/work", "site::pages.work");
    route.view("/capabilities", "site::pages.capabilities");
    route.view("/packages", "site::pages.packages");
    route.view("/process", "site::pages.process");
    route.view("/faq", "site::pages.faq");
    route.view("/quote", "site::pages.quote");

    // Blog index: the shell is a static view, the featured card and the post
    // grid come from the handler.
    route.get("/blog", posts::index);

    // Blog posts: markdown from content/blog, rendered into the shared shell.
    route.get("/blog/{slug}", posts::show);

    // The application's own files - favicon, OG images, robots.txt,
    // sitemap.xml, llms.txt, the Google verification file, and the photo -
    // served from the binary, so no request is ever answered by a static
    // file server. The allowlist lives in the handler.
    route.get("/favicon.png", assets::favicon);
    route.get("/apple-touch-icon.png", assets::apple_touch_icon);
    route.get("/logo.png", assets::logo);
    route.get("/og-light.jpg", assets::og_light);
    route.get("/og-dark.jpg", assets::og_dark);
    route.get("/assets/shayan.jpg", assets::shayan);
    route.get("/robots.txt", assets::robots_txt);
    route.get("/sitemap.xml", assets::sitemap_xml);
    route.get("/llms.txt", assets::llms_txt);
    route.get("/google975df48759d5ace6.html", assets::google_verification);

    // Health check, Laravel convention: GET /up answers 200 when the
    // application and its database are reachable, 500 otherwise.
    route.get("/up", health::handle);

    route.fallback(async || laravel::abort(404));
}
