// Vercel Rust runtime entry point.
//
// The application itself is a Laravel Rust app: routes in src/routes/web.rs
// and src/routes/api.rs, handlers in src/http/handlers, views, blog posts,
// and public files embedded in the binary (see src/app.rs). Vercel runs this
// file as a serverless function, so this adapter boots the application once
// per instance, converts its Axum router's responses to the Lambda payload,
// and hands it every request.
//
// Vercel rewrites (see vercel.json) forward the original route in the query
// string; this adapter reconstructs the original URI so the Laravel router
// sees exactly the path the visitor requested, with any query parameters
// they sent preserved.
use std::collections::HashMap;

use http_body_util::BodyExt;
use tokio::sync::OnceCell;
use tower::ServiceExt;
use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};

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
            let application = app::configure().try_create().expect("the application builds");
            application.boot().await.expect("the application boots");
            application.into_router()
        })
        .await
}

/// Rebuild the visitor's original URI from the rewrite query string, so the
/// router dispatches on the path the browser asked for. Query parameters the
/// visitor sent are preserved, minus the rewrite's own keys.
fn original_uri(method: &str, route: &str, query: &HashMap<String, String>) -> String {
    let path = match (method, route) {
        // Pages: vercel.json sends the page name.
        ("GET", "home") => "/".to_string(),
        ("GET", "work" | "packages" | "capabilities" | "process" | "faq") => {
            format!("/{route}")
        }
        // The quote page (GET) and the form endpoint it posts to (POST).
        ("GET", "quote") => "/quote".to_string(),
        ("POST", "quote") => "/api/quote".to_string(),
        // Blog index and posts.
        ("GET", "blog") => "/blog".to_string(),
        ("GET", "post") => match query.get("slug") {
            Some(slug) => format!("/blog/{slug}"),
            None => "/blog".to_string(),
        },
        // Health checks: the Laravel convention and its plain /health alias.
        (_, "up") => "/up".to_string(),
        (_, "health") => "/health".to_string(),
        // Rewrites that already carry a path (the embedded public files)
        // pass through unchanged.
        (_, path) if path.starts_with('/') => path.to_string(),
        // Unreachable through vercel.json; the router's fallback answers 404.
        _ => "/route-not-found".to_string(),
    };

    let rest: Vec<String> = query
        .iter()
        .filter(|(key, _)| key.as_str() != "route" && key.as_str() != "slug")
        .map(|(key, value)| format!("{key}={value}"))
        .collect();

    if rest.is_empty() {
        path
    } else {
        format!("{path}?{}", rest.join("&"))
    }
}

fn not_found() -> Result<Response<ResponseBody>, Error> {
    Ok(Response::builder()
        .status(404u16)
        .header("Content-Type", "text/plain; charset=utf-8")
        .body(ResponseBody::from("Not found"))?)
}

async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    let Some(route) = req.uri().query().and_then(|q| {
        q.split('&').find_map(|kv| {
            let (key, value) = kv.split_once('=')?;
            (key == "route").then(|| value.to_string())
        })
    }) else {
        // Direct hits on /api/index carry no rewrite parameters.
        return not_found();
    };

    let (parts, body) = req.into_parts();
    // Vercel and uptime checkers send HEAD; axum answers it for GET routes.
    let method = match parts.method {
        http::Method::HEAD => "GET".to_string(),
        ref other => other.as_str().to_string(),
    };

    let query: HashMap<String, String> = parts
        .uri
        .query()
        .unwrap_or_default()
        .split('&')
        .filter_map(|kv| {
            let (key, value) = kv.split_once('=')?;
            Some((key.to_string(), value.to_string()))
        })
        .collect();
    let uri = original_uri(method.as_str(), route.as_str(), &query);

    // The Lambda body is fully buffered before dispatch (form posts are
    // tiny), then rebuilt on the application's own body type, so the router
    // sees the visitor's method, path, headers, and body unchanged.
    let bytes = body.collect().await?.to_bytes();
    let mut builder = http::Request::builder()
        .method(parts.method.clone())
        .uri(uri)
        .version(parts.version);
    for (key, value) in parts.headers.iter() {
        builder = builder.header(key, value);
    }
    let app_request = builder.body(axum::body::Body::from(bytes))?;

    // Router clones are cheap (shared internals); `oneshot` consumes the
    // service, so each invocation gets its own handle to the same router.
    let response = router().await.clone().oneshot(app_request).await?;
    let (app_parts, app_body) = response.into_parts();
    let bytes = app_body.collect().await?.to_bytes();

    let mut builder = Response::builder().status(app_parts.status);
    for (key, value) in app_parts.headers {
        if let Some(key) = key {
            builder = builder.header(key, value);
        }
    }
    builder.body(ResponseBody::from(bytes)).map_err(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(pairs: &[(&str, &str)]) -> HashMap<String, String> {
        pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
    }

    #[test]
    fn pages_map_to_their_routes() {
        assert_eq!(original_uri("GET", "home", &q(&[])), "/");
        assert_eq!(original_uri("GET", "work", &q(&[])), "/work");
        assert_eq!(original_uri("GET", "capabilities", &q(&[])), "/capabilities");
        assert_eq!(original_uri("GET", "quote", &q(&[])), "/quote");
        assert_eq!(original_uri("GET", "blog", &q(&[])), "/blog");
        assert_eq!(original_uri("GET", "up", &q(&[])), "/up");
        assert_eq!(original_uri("GET", "health", &q(&[])), "/health");
    }

    #[test]
    fn the_form_post_maps_to_the_api_endpoint() {
        assert_eq!(original_uri("POST", "quote", &q(&[])), "/api/quote");
        // ...while the quote page stays a GET route.
        assert_eq!(original_uri("GET", "quote", &q(&[])), "/quote");
    }

    #[test]
    fn blog_slugs_rebuild_the_post_path() {
        assert_eq!(
            original_uri("GET", "post", &q(&[("slug", "how-much-does-a-website-cost-2026")])),
            "/blog/how-much-does-a-website-cost-2026"
        );
        assert_eq!(original_uri("GET", "post", &q(&[])), "/blog");
    }

    #[test]
    fn embedded_public_files_pass_through() {
        assert_eq!(original_uri("GET", "/favicon.png", &q(&[])), "/favicon.png");
        assert_eq!(original_uri("GET", "/assets/shayan.jpg", &q(&[])), "/assets/shayan.jpg");
        assert_eq!(
            original_uri("GET", "/google975df48759d5ace6.html", &q(&[])),
            "/google975df48759d5ace6.html"
        );
    }

    #[test]
    fn visitor_query_parameters_survive() {
        assert_eq!(
            original_uri(
                "GET",
                "post",
                &q(&[
                    ("slug", "aeo-get-recommended-by-chatgpt-gemini-claude"),
                    ("utm_source", "x")
                ])
            ),
            "/blog/aeo-get-recommended-by-chatgpt-gemini-claude?utm_source=x"
        );
        assert_eq!(original_uri("GET", "home", &q(&[("preview", "1")])), "/?preview=1");
    }

    #[test]
    fn unknown_routes_fall_back_to_the_404_path() {
        assert_eq!(original_uri("GET", "bogus", &q(&[])), "/route-not-found");
    }
}
