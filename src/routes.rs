// Route table: path+method -> async handler, mirroring the framework
// convention (routes dispatch to handlers with typed payloads).
// Vercel rewrites carry the original route in the query string.
use std::collections::HashMap;
use vercel_runtime::{Error, Request, Response, ResponseBody};

pub async fn route(req: Request) -> Result<Response<ResponseBody>, Error> {
    let (parts, body) = req.into_parts();

    let query: HashMap<String, String> = parts
        .uri
        .query()
        .map(|q| {
            q.split('&')
                .filter_map(|kv| {
                    let mut it = kv.splitn(2, '=');
                    let k = it.next()?.to_string();
                    let v = it.next().unwrap_or("").to_string();
                    Some((k, v))
                })
                .collect()
        })
        .unwrap_or_default();

    let route = query.get("route").map(|s| s.as_str()).unwrap_or("");

    match (parts.method.as_str(), route) {
        ("POST", "quote") => {
            let referer = parts
                .headers
                .get("referer")
                .and_then(|v| v.to_str().ok())
                .map(String::from);
            crate::quote::handle(body, referer).await
        }
        ("GET", "post") => crate::blog::handle(query.get("slug").map(|s| s.as_str())),
        ("GET", "up") => crate::health::handle().await,
        _ => not_found(),
    }
}

fn not_found() -> Result<Response<ResponseBody>, Error> {
    Ok(Response::builder()
        .status(404u16)
        .header("Content-Type", "text/plain; charset=utf-8")
        .body(ResponseBody::from("Not found"))?)
}
