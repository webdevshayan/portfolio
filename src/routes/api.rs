use laravel::prelude::*;

use crate::http::handlers::quote;

/// API routes. Laravel prefixes every URI in this file with `/api`, so the
/// route below answers `POST /api/quote` - the exact endpoint the quote form
/// on the marketing pages submits to. Routes in the api group are stateless:
/// no session, no CSRF check.
pub fn routes(route: &mut Router) {
    route.post("/quote", quote::store);
}
