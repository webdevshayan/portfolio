use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_renders(app: Application) {
    app.get("/").await.assert_ok().assert_see("Shayan Ali");
}

#[laravel::test]
async fn every_marketing_page_renders(app: Application) {
    for path in ["/work", "/capabilities", "/packages", "/process", "/faq", "/quote"] {
        app.get(path).await.assert_ok();
    }
}

#[laravel::test]
async fn the_blog_index_renders(app: Application) {
    app.get("/blog").await.assert_ok().assert_see("FEATURED");
}

#[laravel::test]
async fn a_blog_post_renders(app: Application) {
    app.get("/blog/web-development-services-2026")
        .await
        .assert_ok()
        .assert_see("Shayan Ali");
}

#[laravel::test]
async fn an_unknown_slug_is_a_404(app: Application) {
    app.get("/blog/does-not-exist").await.assert_status(404);
}

#[laravel::test]
async fn the_health_endpoint_answers(app: Application) {
    app.get("/up").await.assert_ok();
}

#[laravel::test]
async fn the_plain_health_route_answers_the_status_json(app: Application) {
    app.get("/health")
        .await
        .assert_ok()
        .assert_see("status")
        .assert_see("ok");
}

#[laravel::test]
async fn public_files_are_served_by_the_application(app: Application) {
    for path in [
        "/favicon.png",
        "/apple-touch-icon.png",
        "/og-light.jpg",
        "/og-dark.jpg",
        "/app.css",
        "/robots.txt",
        "/sitemap.xml",
        "/llms.txt",
        "/assets/shayan.jpg",
    ] {
        app.get(path).await.assert_ok();
    }
}
