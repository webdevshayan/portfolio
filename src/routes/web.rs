use laravel::prelude::*;

use crate::http::handlers::{health, posts};

/// Pages and the blog, registered without a middleware group: every route
/// here is public, stateless, and read-only.
pub fn routes(route: &mut Router) {
    // Marketing pages: static views, registered directly on the route.
    route.view("/", "pages.home");
    route.view("/work", "pages.work");
    route.view("/capabilities", "pages.capabilities");
    route.view("/packages", "pages.packages");
    route.view("/process", "pages.process");
    route.view("/faq", "pages.faq");
    route.view("/quote", "pages.quote");

    // Blog index: the shell is a static view, the featured card and the post
    // grid come from the handler.
    route.get("/blog", posts::index);

    // Blog posts: markdown from content/blog, rendered into the shared shell.
    route.get("/blog/{slug}", posts::show);

    // Health check, Laravel convention: GET /up answers 200 when the
    // application and its database are reachable, 500 otherwise.
    route.get("/up", health::handle);

    route.fallback(async || laravel::abort(404));
}
