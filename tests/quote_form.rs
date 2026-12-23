use laravel::testing::prelude::*;

/// The full quote-form contract, over real HTTP against the router: a valid
/// submission persists into the dev JSONL store and 303-redirects back
/// with `submitted=1`; a forged subject is rejected with `error=1` and
/// nothing is stored.
#[laravel::test]
async fn the_quote_form_persists_and_redirects(app: Application) {
    let db = std::env::temp_dir().join(format!("pf-quote-test-{}.jsonl", std::process::id()));
    let _ = std::fs::remove_file(&db);
    // Safe: async tests run on a current-thread runtime, so nothing reads
    // the environment concurrently while it is updated.
    unsafe { std::env::set_var("DEV_DATABASE_PATH", &db) };

    let ok = app
        .post("/api/quote")
        .form([
            ("name", "Hamza Tariq"),
            ("contact", "hamza@example.com"),
            ("subject", "Scope: Business Landing Page ($380)"),
            ("reply_via", "WhatsApp"),
            ("body", "Need a landing page for a clinic"),
        ])
        .await;
    ok.assert_status(303).assert_redirect_contains("submitted=1");

    let conn = app::db::Db::connect(&app::config::DbConfig::from_env())
        .await
        .expect("connect to dev database");
    assert_eq!(
        app::models::QuoteSubmission::count(&conn).await.unwrap(),
        1,
        "the valid submission is stored"
    );

    let forged = app
        .post("/api/quote")
        .form([
            ("name", "Attacker"),
            ("contact", "attacker@example.com"),
            ("subject", "Free Consulting"),
            ("reply_via", "Email"),
            ("body", "please"),
        ])
        .await;
    forged.assert_status(303).assert_redirect_contains("error=1");

    assert_eq!(
        app::models::QuoteSubmission::count(&conn).await.unwrap(),
        1,
        "the forged subject is rejected and nothing is stored"
    );

    let _ = std::fs::remove_file(&db);
}
