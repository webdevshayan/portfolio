use axum::body::Bytes;
use http::HeaderMap;
use laravel::http::Response;

use crate::config::DbConfig;
use crate::quote;

/// Store a quote submission: parse the urlencoded form body, validate it
/// against the exact allowlists the UI offers, persist it, and redirect back
/// to the source page with a status flag. The form stays a plain HTML POST,
/// so it works without JavaScript.
pub async fn store(headers: HeaderMap, body: Bytes) -> laravel::Result<Response> {
    let referer = headers
        .get("referer")
        .and_then(|v| v.to_str().ok())
        .map(String::from);

    let (status, location) = quote::process(&body, referer.as_deref(), &DbConfig::from_env()).await;

    Ok(Response::new(
        axum::response::Response::builder()
            .status(status)
            .header("Location", location)
            .body(axum::body::Body::empty())
            .expect("static response parts"),
    ))
}
