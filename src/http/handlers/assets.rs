// The application's own files, served from inside the binary.
//
// Every file the visitor can fetch - favicon, OG images, robots.txt,
// sitemap.xml, llms.txt, the Google verification file, the photo - ships
// embedded at build time and is served by this allowlist, so the deployed
// application answers every request itself: nothing ever falls through to a
// static file server. Paths not in the allowlist never resolve, which keeps
// the route set closed even though the embedded directory could serve more.
use include_dir::{Dir, include_dir};
use laravel::http::Response;

pub static PUBLIC: Dir = include_dir!("$CARGO_MANIFEST_DIR/public");

/// `(embedded path, content type)` for exactly the URLs the site exposes.
const FILES: &[(&str, &str)] = &[
    ("favicon.png", "image/png"),
    ("apple-touch-icon.png", "image/png"),
    ("logo.png", "image/png"),
    ("og-light.jpg", "image/jpeg"),
    ("og-dark.jpg", "image/jpeg"),
    ("assets/shayan.jpg", "image/jpeg"),
    ("app.css", "text/css; charset=utf-8"),
    ("robots.txt", "text/plain; charset=utf-8"),
    ("sitemap.xml", "application/xml"),
    ("llms.txt", "text/plain; charset=utf-8"),
    ("google975df48759d5ace6.html", "text/html; charset=utf-8"),
];

/// Serve one embedded file, or 404 when the path is not in the allowlist.
async fn serve(path: &'static str) -> laravel::Result<Response> {
    let Some((_, content_type)) = FILES.iter().find(|(known, _)| *known == path) else {
        return Err(laravel::abort(404));
    };
    let Some(file) = PUBLIC.get_file(path) else {
        return Err(laravel::abort(404));
    };

    Ok(Response::new(
        axum::response::Response::builder()
            .status(axum::http::StatusCode::OK)
            .header("Content-Type", *content_type)
            .header("Cache-Control", "public, max-age=3600")
            .body(axum::body::Body::from(file.contents().to_vec()))
            .expect("static response parts"),
    ))
}

/// One named handler per URL, each pinned to its allowlisted file.
pub async fn favicon() -> laravel::Result<Response> {
    serve("favicon.png").await
}

pub async fn apple_touch_icon() -> laravel::Result<Response> {
    serve("apple-touch-icon.png").await
}

pub async fn logo() -> laravel::Result<Response> {
    serve("logo.png").await
}

pub async fn og_light() -> laravel::Result<Response> {
    serve("og-light.jpg").await
}

pub async fn og_dark() -> laravel::Result<Response> {
    serve("og-dark.jpg").await
}

pub async fn shayan() -> laravel::Result<Response> {
    serve("assets/shayan.jpg").await
}

/// The compiled Tailwind stylesheet, built from tailwind.config.js + input.css.
pub async fn app_css() -> laravel::Result<Response> {
    serve("app.css").await
}

pub async fn robots_txt() -> laravel::Result<Response> {
    serve("robots.txt").await
}

pub async fn sitemap_xml() -> laravel::Result<Response> {
    serve("sitemap.xml").await
}

pub async fn llms_txt() -> laravel::Result<Response> {
    serve("llms.txt").await
}

pub async fn google_verification() -> laravel::Result<Response> {
    serve("google975df48759d5ace6.html").await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_allowlisted_file_is_embedded() {
        for (path, _) in FILES {
            assert!(PUBLIC.get_file(path).is_some(), "{path} is missing");
        }
    }
}
