use crate::blog;
use crate::site;
use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    let posts: Vec<_> = blog::summaries().await.into_iter().take(3).collect();

    inertia::render(
        "Home",
        props! {
            name => site::NAME,
            role => site::ROLE,
            availability => site::AVAILABILITY,
            stats => site::stats(),
            projects => site::projects(),
            links => site::links(),
            posts => posts,
        },
    )
}
