// Vercel Rust runtime entry point.
// Every request flows through the same route table as local dev:
// routes -> async handlers -> typed models -> libsql (Turso / SQLite).
use vercel_runtime::{run, service_fn, Error, Request, Response, ResponseBody};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

async fn handler(req: Request) -> Result<Response<ResponseBody>, Error> {
    portfolio_server::routes::route(req).await
}
