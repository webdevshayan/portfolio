// Health endpoint. Laravel convention: GET /up returns 200 when the app and
// its database are reachable, 500 otherwise.
use crate::{config, db};
use vercel_runtime::{Error, Response, ResponseBody};

pub async fn handle() -> Result<Response<ResponseBody>, Error> {
    let ok = match db::connect(&config::DbConfig::from_env()).await {
        Ok(conn) => db::ping(&conn).await.is_ok(),
        Err(_) => false,
    };
    let (status, payload) = if ok {
        (200u16, serde_json::json!({"status": "ok", "up": true}))
    } else {
        (500u16, serde_json::json!({"status": "error", "up": false}))
    };
    Ok(Response::builder()
        .status(status)
        .header("Content-Type", "application/json")
        .body(ResponseBody::from(payload.to_string()))?)
}
