// Vercel Rust runtime entry point.
//
// The application itself is a Laravel Rust app: routes in src/routes/web.rs
// and src/routes/api.rs, handlers in src/http/handlers, views in
// resources/views. Vercel runs it as a serverless function, so this adapter
// boots the application once per instance, converts its Axum router's
// responses to the Lambda payload, and hands it every request.
//
// Vercel rewrites (see vercel.json) forward the original route in the query
// string; this adapter reconstructs the original path so the Laravel router
// sees exactly the URI the visitor requested.
use std::collections::HashMap;

use http_body_util::BodyExt;
use tokio::sync::OnceCell;
use tower::ServiceExt;
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

/// The Laravel router, built once per serverless instance and reused for
/// every invocation on that instance (warm invocations skip the boot).
static ROUTER: OnceCell<axum::Router> = OnceCell::const_new();

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

/// Boot the application and turn it into its Axum router, as the deployment
/// guide describes for serving the router yourself.
async fn router() -> &'static axum::Router {
    ROUTER
        .get_or_init(|| async {
            let application = app::configure()
                .try_create()
                .expect("the application builds");
            application.boot().await.expect("the application boots");
            application.into_router()
        })
        .await
}

/// Rebuild the visitor's original URI from the rewrite query string, so the
/// router dispatches on the path the browser asked for.
fn original_uri(route: Option<&String>, query: &HashMap<String, String>) -> String {
    match route.map(String::as_str) {
        // Pages: vercel.json sends the page name (empty means home).
        Some("page") => {
            let page = query.get("page").map(String::as_str).unwrap_or("home");
            if page.is_empty() || page == "home" {
                "/".to_string()
            } else {
                format!("/{page}")
            }
        }
        // Blog post: /blog/<slug>, same shape the router registers.
        Some("post") => format!("/blog/{}", query.get("slug").map(String::as_str).unwrap_or("")),
        // The quote form endpoint (POST /api/quote).
        Some("quote") => "/api/quote".to_string(),
        // Health check.
        Some("up") => "/up".to_string(),
        // No rewrite matched: answer 404 instead of serving the home page.
        _ => "/__not_found__".to_string(),
    }
}

async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    let (parts, body) = req.into_parts();
    let bytes = body.collect().await?.to_bytes();

    let query: HashMap<String, String> = parts
        .uri
        .query()
        .map(|q| {
            q.split('&')
                .filter_map(|kv| {
                    let mut it = kv.splitn(2, '=');
                    Some((it.next()?.to_string(), it.next().unwrap_or("").to_string()))
                })
                .collect()
        })
        .unwrap_or_default();

    let method = parts.method.clone();
    let path = original_uri(query.get("route"), &query);

    // Carry the visitor's own query flags (e.g. ?submitted=1 from the quote
    // form redirect) onto the rebuilt URI; the adapter's routing params are
    // consumed and must not leak into the app.
    const RESERVED: [&str; 3] = ["route", "page", "slug"];
    let extra: Vec<String> = query
        .iter()
        .filter(|(k, _)| !RESERVED.contains(&k.as_str()))
        .map(|(k, v)| format!("{k}={v}"))
        .collect();
    let uri = if extra.is_empty() {
        path
    } else {
        format!("{path}?{}", extra.join("&"))
    };

    // Rebuild the request with the original headers (referer, content-type,
    // forwarded headers) so handlers see exactly what the visitor sent.
    let request = parts
        .headers
        .iter()
        .fold(
            http::Request::builder().method(method).uri(uri),
            |builder, (name, value)| builder.header(name, value),
        )
        .body(axum::body::Body::from(bytes))?;

    let response = router().await.clone().oneshot(request).await?;
    let (response_parts, response_body) = response.into_parts();
    let response_bytes = response_body.collect().await?.to_bytes();

    let builder = Response::builder().status(response_parts.status);
    let builder = response_parts.headers.iter().fold(builder, |builder, (name, value)| {
        // Hop-by-hop framing headers are recomputed by the runtime.
        if name == "content-length" || name == "transfer-encoding" {
            builder
        } else {
            builder.header(name, value)
        }
    });
    Ok(builder
        .header("content-length", response_bytes.len())
        .body(ResponseBody::from(response_bytes.to_vec()))?)
}
