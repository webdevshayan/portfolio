use crate::blog;
use crate::site;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

pub async fn index() -> Page {
    inertia::render(
        "Blog/Index",
        props! {
            name => site::NAME,
            role => site::ROLE,
            availability => site::AVAILABILITY,
            links => site::links(),
            posts => blog::summaries().await,
        },
    )
}

pub async fn show(Params(slug): Params<String>) -> laravel::Result<Page> {
    let Some(post) = blog::find(&slug).await else {
        return Err(laravel::abort(404));
    };

    Ok(inertia::render(
        "Blog/Show",
        props! {
            name => site::NAME,
            role => site::ROLE,
            availability => site::AVAILABILITY,
            links => site::links(),
            post => post,
        },
    ))
}
