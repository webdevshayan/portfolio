// Typed model. Columns are concrete types; the allowlists mirror the exact
// values the quote form submits, so a crafted request can never invent a
// scope or a reply channel that the UI does not offer.
use crate::db::{Db, DbResult};

#[derive(Debug, Clone, PartialEq)]
pub struct QuoteSubmission {
    pub name: String,
    pub contact: String,
    pub subject: String,
    pub reply_via: String,
    pub body: String,
    pub source: String,
}

pub const SUBJECTS: [&str; 3] = [
    "Scope: Business Landing Page ($380)",
    "Scope: Complete Website System ($850)",
    "Scope: Answer Engine Optimization (Google AI & ChatGPT)",
];

pub const REPLY_CHANNELS: [&str; 4] = ["Email", "WhatsApp", "Instagram", "Google Meet"];

impl QuoteSubmission {
    pub async fn save(&self, db: &Db) -> DbResult<u64> {
        db.insert_quote(self).await
    }

    pub async fn count(db: &Db) -> DbResult<i64> {
        db.count_quotes().await
    }
}

/// Idempotent migration helper kept next to the model it serves.
pub async fn migrate(db: &Db) -> DbResult<()> {
    db.migrate().await
}
