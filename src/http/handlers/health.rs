// Health endpoint. Laravel convention: GET /up returns 200 when the app and
// its database are reachable, 500 otherwise.
use laravel::http::Response;

use crate::{config, db};

pub async fn handle() -> laravel::Result<Response> {
    let cfg = config::DbConfig::from_env();
    // No database configured (a bare Vercel function has no writable SQLite
    // path): the reachable handler itself proves the app is up. With a
    // database configured, health includes the database ping.
    let ok = if cfg.is_remote() {
        match db::connect(&cfg).await {
            Ok(conn) => db::ping(&conn).await.is_ok(),
            Err(_) => false,
        }
    } else {
        true
    };
    let (status, payload) = if ok {
        (
            axum::http::StatusCode::OK,
            serde_json::json!({"status": "ok", "up": true}),
        )
    } else {
        (
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            serde_json::json!({"status": "error", "up": false}),
        )
    };
    Ok(Response::new(
        axum::response::Response::builder()
            .status(status)
            .header("Content-Type", "application/json")
            .body(axum::body::Body::from(payload.to_string()))
            .expect("static response parts"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn local_database_pings() {
        let conn = db::connect(&config::DbConfig::from_env()).await.expect("connect");
        assert!(db::ping(&conn).await.is_ok(), "ping should succeed");
    }
}
