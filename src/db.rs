// Database access. One client, two modes:
//   - Turso (libSQL) over HTTP in production: TURSO_DATABASE_URL + TURSO_AUTH_TOKEN
//   - embedded SQLite file in development: data/dev.db
// One migration API, idempotent DDL, same typed model code on both modes.
use crate::config::DbConfig;
use libsql::{params, Builder, Connection};

pub const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS quote_submissions (\
id INTEGER PRIMARY KEY AUTOINCREMENT, \
name TEXT NOT NULL, \
contact TEXT NOT NULL, \
subject TEXT NOT NULL, \
reply_via TEXT NOT NULL, \
body TEXT NOT NULL DEFAULT '', \
source TEXT NOT NULL DEFAULT '', \
created_at TEXT NOT NULL DEFAULT (datetime('now')))";

pub async fn connect(cfg: &DbConfig) -> Result<Connection, libsql::Error> {
    let db = match (cfg.turso_url.clone(), cfg.turso_token.clone()) {
        // Production: remote Turso. Both URL and token are required.
        (Some(url), Some(token)) => Builder::new_remote(url, token).build().await?,
        // Development: embedded SQLite file.
        _ => {
            if let Some(parent) = std::path::Path::new(&cfg.dev_path).parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            Builder::new_local(&cfg.dev_path).build().await?
        }
    };
    let conn = db.connect()?;
    migrate(&conn).await?;
    Ok(conn)
}

pub async fn migrate(conn: &Connection) -> Result<(), libsql::Error> {
    conn.execute(SCHEMA, params![]).await.map(|_| ())
}

/// Simple ping used by the /up health endpoint. `execute` rejects statements
/// that return rows (libsql: `ExecuteReturnedRows`), so the ping uses `query`.
pub async fn ping(conn: &Connection) -> Result<(), libsql::Error> {
    let mut rows = conn.query("SELECT 1", params![]).await?;
    let _ = rows.next().await?;
    Ok(())
}
