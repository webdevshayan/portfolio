use laravel::prelude::*;

use crate::http::handlers::{blog, home};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/blog", blog::index);
    route.get("/blog/{slug}", blog::show);

    route.fallback(async || laravel::abort(404));
}
