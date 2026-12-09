use laravel::testing::prelude::*;

#[laravel::test]
async fn home_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn blog_index_renders(app: Application) {
    app.get("/blog").await.assert_ok();
}

#[laravel::test]
async fn blog_show_renders_a_known_post(app: Application) {
    app.get("/blog/2026-12-09-agent-fleet-needs-manager").await.assert_ok();
}

#[laravel::test]
async fn blog_show_404s_an_unknown_post(app: Application) {
    app.get("/blog/does-not-exist").await.assert_status(404);
}

#[laravel::test]
async fn blog_slug_traversal_is_rejected(app: Application) {
    app.get("/blog/..%2F..%2Fsecrets").await.assert_client_error();
}
