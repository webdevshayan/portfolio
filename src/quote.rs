// Quote form handler: parse -> validate against the exact UI allowlists ->
// persist -> redirect back to the source page with a status flag.
// The form stays a plain HTML POST, so it works without JavaScript.
use crate::config::DbConfig;
use crate::models::{QuoteSubmission, REPLY_CHANNELS, SUBJECTS};

/// Parse and validate a urlencoded form body. Every field is bounded and the
/// subject / reply channel must be one of the values the form actually offers.
pub fn parse_and_validate(body: &[u8]) -> Result<QuoteSubmission, &'static str> {
    let mut name = String::new();
    let mut contact = String::new();
    let mut subject = String::new();
    let mut reply_via = String::new();
    let mut text = String::new();

    for (k, v) in form_urlencoded::parse(body) {
        match k.as_ref() {
            "name" => name = v.trim().to_string(),
            "contact" => contact = v.trim().to_string(),
            "subject" => subject = v.to_string(),
            "reply_via" => reply_via = v.to_string(),
            "body" => text = v.trim().to_string(),
            _ => {}
        }
    }

    if !(2..=80).contains(&name.chars().count()) {
        return Err("name");
    }
    if !(3..=120).contains(&contact.chars().count()) {
        return Err("contact");
    }
    if !SUBJECTS.contains(&subject.as_str()) {
        return Err("subject");
    }
    if !REPLY_CHANNELS.contains(&reply_via.as_str()) {
        return Err("reply_via");
    }
    if text.chars().count() > 2000 {
        return Err("body");
    }

    Ok(QuoteSubmission {
        name,
        contact,
        subject,
        reply_via,
        body: text,
        source: String::new(),
    })
}

/// 303 redirect back to the page the form was submitted from, with a flag the
/// page shows as a single status line.
pub fn redirect_target(referer: Option<&str>, ok: bool) -> String {
    let path = referer
        .and_then(|r| http::Uri::try_from(r).ok())
        .map(|u| u.path().to_string())
        .unwrap_or_default();
    let page = if path.starts_with("/quote") { "/quote" } else { "/" };
    let flag = if ok { "submitted=1" } else { "error=1" };
    format!("{page}?{flag}#quote-form")
}

async fn referer_path(referer: Option<&str>) -> String {
    referer
        .and_then(|r| http::Uri::try_from(r).ok())
        .map(|u| u.path().to_string())
        .unwrap_or_default()
}

/// Testable core: validate, persist, and decide the redirect.
pub async fn process(body: &[u8], referer: Option<&str>, cfg: &DbConfig) -> (u16, String) {
    match parse_and_validate(body) {
        Ok(mut sub) => {
            sub.source = referer_path(referer).await;
            let ok = match crate::db::Db::connect(cfg).await {
                Ok(conn) => sub.save(&conn).await.is_ok(),
                Err(_) => false,
            };
            (303, redirect_target(referer, ok))
        }
        Err(_) => (303, redirect_target(referer, false)),
    }
}

// The HTTP glue for this core lives in src/http/handlers/quote.rs, which is
// the Laravel Rust convention: handlers stay thin, the logic stays testable.

#[cfg(test)]
mod tests {
    use super::*;

    fn dev_cfg(path: &std::path::Path) -> DbConfig {
        DbConfig {
            turso_url: None,
            turso_token: None,
            dev_path: path.to_string_lossy().to_string(),
            // Tests of the local JSONL workflow run with the opt-in enabled,
            // matching QUOTE_LOCAL_FILE=1 in the environment.
            local_file: true,
        }
    }

    #[tokio::test]
    async fn submission_fails_closed_when_no_store_is_configured() {
        // Production context: no Turso credentials and no QUOTE_LOCAL_FILE=1.
        let db = std::env::temp_dir().join(format!("pf-quote-closed-{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&db);
        let c = DbConfig {
            turso_url: None,
            turso_token: None,
            dev_path: db.to_string_lossy().to_string(),
            local_file: false,
        };
        let body = b"name=Hamza+Tariq&contact=hamza%40example.com&subject=Scope%3A%20Business%20Landing%20Page%20%28%24380%29&reply_via=WhatsApp&body=Need+a+landing+page";
        let (status, loc) = process(body, Some("https://webdevshayan.vercel.app/quote"), &c).await;
        assert_eq!(status, 303);
        assert!(loc.starts_with("/quote?error=1#quote-form"), "loc: {loc}");
        assert!(!db.exists(), "nothing may be persisted");
        let _ = std::fs::remove_file(&db);
    }

    #[tokio::test]
    async fn valid_submission_persists() {
        let db = std::env::temp_dir().join(format!("pf-quote-ok-{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&db);
        let c = dev_cfg(&db);
        let body = b"name=Hamza+Tariq&contact=hamza%40example.com&subject=Scope%3A%20Business%20Landing%20Page%20%28%24380%29&reply_via=WhatsApp&body=Need+a+landing+page+for+a+clinic";
        let (status, loc) = process(body, Some("https://webdevshayan.vercel.app/quote"), &c).await;
        assert_eq!(status, 303);
        assert!(loc.starts_with("/quote?submitted=1#quote-form"), "loc: {loc}");
        let conn = crate::db::Db::connect(&c).await.expect("db");
        assert_eq!(QuoteSubmission::count(&conn).await.unwrap(), 1);
        let _ = std::fs::remove_file(&db);
    }

    #[tokio::test]
    async fn forged_subject_is_rejected() {
        let db = std::env::temp_dir().join(format!("pf-quote-bad-{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&db);
        let c = dev_cfg(&db);
        let body = b"name=Attacker&contact=attacker%40example.com&subject=Free+Consulting&reply_via=Email";
        let (status, loc) = process(body, None, &c).await;
        assert_eq!(status, 303);
        assert!(loc.starts_with("/?error=1#quote-form"), "loc: {loc}");
        let conn = crate::db::Db::connect(&c).await.expect("db");
        assert_eq!(QuoteSubmission::count(&conn).await.unwrap(), 0);
        let _ = std::fs::remove_file(&db);
    }

    #[tokio::test]
    async fn ampersand_scope_value_is_accepted_verbatim() {
        let db = std::env::temp_dir().join(format!("pf-quote-amp-{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&db);
        let body = b"name=Hina+Raza&contact=%40hina&subject=Scope%3A%20Answer%20Engine%20Optimization%20%28Google%20AI%20%26%20ChatGPT%29&reply_via=Google+Meet";
        let parsed = parse_and_validate(body).expect("valid");
        assert_eq!(
            parsed.subject,
            "Scope: Answer Engine Optimization (Google AI & ChatGPT)"
        );
        assert_eq!(parsed.reply_via, "Google Meet");
        let _ = std::fs::remove_file(&db);
    }

    #[test]
    fn redirect_targets() {
        assert!(redirect_target(Some("https://webdevshayan.vercel.app/quote"), true).starts_with("/quote?submitted=1"));
        assert!(redirect_target(None, true).starts_with("/?submitted=1"));
        assert!(redirect_target(Some("https://webdevshayan.vercel.app/"), false).contains("error=1"));
    }

    #[test]
    fn name_must_be_long_enough() {
        let body =
            b"name=a&contact=abc%40def.com&subject=Scope%3A%20Business%20Landing%20Page%20%28%24380%29&reply_via=Email";
        assert!(parse_and_validate(body).is_err());
    }
}
