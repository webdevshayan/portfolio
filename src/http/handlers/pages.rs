use http::HeaderMap;
use laravel::prelude::*;
use laravel::view::View;

/// The visitor's saved theme, read from the `theme` cookie: "dark" makes the
/// server render the theme toggle already checked, so the very first paint
/// matches the choice instead of flashing light and correcting itself in
/// JavaScript. A missing or unreadable cookie answers "light".
pub fn theme(headers: &HeaderMap) -> &'static str {
    let cookies = headers
        .get("cookie")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    for pair in cookies.split(';') {
        let mut parts = pair.trim().splitn(2, '=');
        if parts.next() == Some("theme") && parts.next() == Some("dark") {
            return "dark";
        }
    }
    "light"
}

/// Marketing pages: static views whose only dynamic value is the theme, so a
/// small macro keeps the seven handlers uniform.
macro_rules! page {
    ($name:ident, $template:literal) => {
        pub async fn $name(headers: HeaderMap) -> laravel::Result<View> {
            Ok(view($template, data! { theme => theme(&headers) }))
        }
    };
}

page!(home, "site::pages.home");
page!(work, "site::pages.work");
page!(capabilities, "site::pages.capabilities");
page!(packages, "site::pages.packages");
page!(process, "site::pages.process");
page!(faq, "site::pages.faq");
page!(quote, "site::pages.quote");
