// Typed model. Columns are concrete types; the allowlists mirror the exact
// values the quote form submits, so a crafted request can never invent a
// scope or a reply channel that the UI does not offer.
use crate::db;
use libsql::{Connection, params};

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
    pub async fn save(&self, conn: &Connection) -> Result<u64, libsql::Error> {
        conn.execute(
            "INSERT INTO quote_submissions (name, contact, subject, reply_via, body, source) \
             VALUES (?, ?, ?, ?, ?, ?)",
            params![
                self.name.as_str(),
                self.contact.as_str(),
                self.subject.as_str(),
                self.reply_via.as_str(),
                self.body.as_str(),
                self.source.as_str()
            ],
        )
        .await
    }

    pub async fn count(conn: &Connection) -> Result<i64, libsql::Error> {
        let mut rows = conn.query("SELECT COUNT(*) FROM quote_submissions", params![]).await?;
        match rows.next().await? {
            Some(row) => Ok(row.get::<i64>(0)?),
            None => Ok(0),
        }
    }
}

/// Idempotent migration helper kept next to the model it serves.
pub async fn migrate(conn: &Connection) -> Result<(), libsql::Error> {
    db::migrate(conn).await
}
