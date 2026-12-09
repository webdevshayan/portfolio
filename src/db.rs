//! Application data plane.
//!
//! The portfolio talks to Turso (libSQL over HTTPS) whenever `TURSO_DATABASE_URL`
//! is set, and falls back to a plain SQLite file when it is not. Framework
//! services (sessions, cache, queue) keep using the framework's own SQLite
//! connection configured in `src/config/database.rs`; this module is for the
//! application's own tables.
//!
//! Both backends share one async API: [`execute`] for writes and [`query`] for
//! reads over plain SQL with positional parameters.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use libsql::{Builder, Database};
use thiserror::Error;
use tokio::sync::OnceCell;

/// Turso database URL, e.g. `libsql://portfolio-shayan.turso.io`.
pub const TURSO_URL_ENV: &str = "TURSO_DATABASE_URL";
/// Turso auth token created with `turso db tokens create`. Optional for local
/// `turso dev` servers, which accept unauthenticated connections.
pub const TURSO_TOKEN_ENV: &str = "TURSO_AUTH_TOKEN";
/// Fallback SQLite URL, e.g. `sqlite://storage/app/database.sqlite?mode=rwc`.
pub const DATABASE_URL_ENV: &str = "DATABASE_URL";
/// SQLite file used when neither `TURSO_DATABASE_URL` nor `DATABASE_URL` is set.
pub const DEFAULT_SQLITE_PATH: &str = "storage/app/database.sqlite";

/// A single SQL value, backend-neutral.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
    Blob(Vec<u8>),
}

impl Value {
    pub fn text(value: impl Into<String>) -> Self {
        Self::Text(value.into())
    }

    pub fn int(value: i64) -> Self {
        Self::Integer(value)
    }
}

/// One result row: column values in order.
pub type Row = Vec<Value>;

/// Which database the application data plane points at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Backend {
    /// Turso (libSQL over HTTPS), selected by `TURSO_DATABASE_URL`.
    Turso { url: String, token: Option<String> },
    /// Local SQLite file used when the Turso variables are absent.
    Sqlite { path: PathBuf },
}

impl Backend {
    /// Resolve the backend from the process environment: Turso first, SQLite
    /// as fallback when the Turso variables are missing or empty.
    pub fn resolve() -> Result<Self, Error> {
        match non_empty_env(TURSO_URL_ENV) {
            Some(url) => Self::from_turso_url(url),
            None => Self::fallback_sqlite(),
        }
    }

    fn from_turso_url(url: String) -> Result<Self, Error> {
        let reason = match url.split_once(':').map(|(scheme, _)| scheme) {
            Some("libsql") | Some("https") | Some("http") => {
                return Ok(Self::Turso {
                    url,
                    token: non_empty_env(TURSO_TOKEN_ENV),
                });
            }
            Some("turso") => {
                "turso:// names a new-engine Turso database, which the libSQL client cannot open. \
                 Point TURSO_DATABASE_URL at a libSQL database (libsql://)."
            }
            _ => "expected a libsql://, https:// or http:// URL",
        };
        Err(Error::InvalidTursoUrl {
            url,
            reason: reason.to_owned(),
        })
    }

    fn fallback_sqlite() -> Result<Self, Error> {
        match non_empty_env(DATABASE_URL_ENV) {
            Some(url) => Self::from_sqlite_url(&url),
            None => Ok(Self::Sqlite {
                path: PathBuf::from(DEFAULT_SQLITE_PATH),
            }),
        }
    }

    fn from_sqlite_url(url: &str) -> Result<Self, Error> {
        let rest = url
            .strip_prefix("sqlite:")
            .ok_or_else(|| Error::InvalidSqliteUrl {
                url: url.to_owned(),
                reason: "expected a sqlite:// URL".to_owned(),
            })?
            .trim_start_matches("//");
        let path = rest.split('?').next().unwrap_or_default();
        if path.is_empty() {
            return Err(Error::InvalidSqliteUrl {
                url: url.to_owned(),
                reason: "missing file path".to_owned(),
            });
        }
        Ok(Self::Sqlite {
            path: PathBuf::from(path),
        })
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("invalid Turso URL {url:?}: {reason}")]
    InvalidTursoUrl { url: String, reason: String },
    #[error("invalid SQLite URL {url:?}: {reason}")]
    InvalidSqliteUrl { url: String, reason: String },
    #[error("Turso query failed: {0}")]
    Remote(#[from] libsql::Error),
    #[error("SQLite query failed: {0}")]
    Local(#[from] rusqlite::Error),
    #[error("background task failed: {0}")]
    Task(String),
}

enum Handle {
    Remote(Database),
    Local(Arc<Mutex<rusqlite::Connection>>),
}

static HANDLE: OnceCell<Handle> = OnceCell::const_new();

/// Shared database handle, built once from the resolved backend.
async fn handle() -> Result<&'static Handle, Error> {
    HANDLE
        .get_or_try_init(|| async {
            match Backend::resolve()? {
                Backend::Turso { url, token } => {
                    tracing::info!(url, database = "turso", "connecting to Turso");
                    Ok(Handle::Remote(
                        Builder::new_remote(url, token.unwrap_or_default()).build().await?,
                    ))
                }
                Backend::Sqlite { path } => {
                    tracing::info!(path = %path.display(), database = "sqlite", "using local SQLite");
                    Ok(Handle::Local(Arc::new(Mutex::new(rusqlite::Connection::open(&path)?))))
                }
            }
        })
        .await
}

/// Run a write statement, returning the number of affected rows.
pub async fn execute(sql: &str, params: &[Value]) -> Result<u64, Error> {
    match handle().await? {
        Handle::Remote(database) => {
            let connection = database.connect()?;
            let params: Vec<libsql::Value> = params.iter().map(libsql_from).collect();
            Ok(connection
                .execute(sql, libsql::params::params_from_iter(params))
                .await?)
        }
        Handle::Local(connection) => {
            let sql = sql.to_owned();
            let params = params.to_vec();
            let connection = Arc::clone(connection);
            tokio::task::spawn_blocking(move || {
                let connection = connection.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                let affected = connection.execute(&sql, rusqlite::params_from_iter(params.iter()))?;
                Ok(affected as u64)
            })
            .await
            .map_err(|error| Error::Task(error.to_string()))?
        }
    }
}

/// Run a read statement, returning every produced row in column order.
pub async fn query(sql: &str, params: &[Value]) -> Result<Vec<Row>, Error> {
    match handle().await? {
        Handle::Remote(database) => {
            let connection = database.connect()?;
            let params: Vec<libsql::Value> = params.iter().map(libsql_from).collect();
            let mut rows = connection.query(sql, libsql::params::params_from_iter(params)).await?;
            let mut results = Vec::new();
            while let Some(row) = rows.next().await? {
                let count = row.column_count();
                let mut values = Vec::with_capacity(count as usize);
                for index in 0..count {
                    values.push(row.get_value(index)?.into());
                }
                results.push(values);
            }
            Ok(results)
        }
        Handle::Local(connection) => {
            let sql = sql.to_owned();
            let params = params.to_vec();
            let connection = Arc::clone(connection);
            tokio::task::spawn_blocking(move || {
                let connection = connection.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
                let mut statement = connection.prepare(&sql)?;
                let count = statement.column_count();
                let mut rows = statement.query(rusqlite::params_from_iter(params.iter()))?;
                let mut results = Vec::new();
                while let Some(row) = rows.next()? {
                    let mut values = Vec::with_capacity(count);
                    for index in 0..count {
                        let value: rusqlite::types::Value = row.get(index)?;
                        values.push(value.into());
                    }
                    results.push(values);
                }
                Ok(results)
            })
            .await
            .map_err(|error| Error::Task(error.to_string()))?
        }
    }
}

fn libsql_from(value: &Value) -> libsql::Value {
    match value {
        Value::Null => libsql::Value::Null,
        Value::Integer(inner) => libsql::Value::Integer(*inner),
        Value::Real(inner) => libsql::Value::Real(*inner),
        Value::Text(inner) => libsql::Value::Text(inner.clone()),
        Value::Blob(inner) => libsql::Value::Blob(inner.clone()),
    }
}

impl From<libsql::Value> for Value {
    fn from(value: libsql::Value) -> Self {
        match value {
            libsql::Value::Null => Self::Null,
            libsql::Value::Integer(inner) => Self::Integer(inner),
            libsql::Value::Real(inner) => Self::Real(inner),
            libsql::Value::Text(inner) => Self::Text(inner),
            libsql::Value::Blob(inner) => Self::Blob(inner),
        }
    }
}

impl From<rusqlite::types::Value> for Value {
    fn from(value: rusqlite::types::Value) -> Self {
        match value {
            rusqlite::types::Value::Null => Self::Null,
            rusqlite::types::Value::Integer(inner) => Self::Integer(inner),
            rusqlite::types::Value::Real(inner) => Self::Real(inner),
            rusqlite::types::Value::Text(inner) => Self::Text(inner),
            rusqlite::types::Value::Blob(inner) => Self::Blob(inner),
        }
    }
}

impl rusqlite::types::ToSql for Value {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        use rusqlite::types::{ToSqlOutput, ValueRef};
        let borrowed = match self {
            Self::Null => ValueRef::Null,
            Self::Integer(inner) => ValueRef::Integer(*inner),
            Self::Real(inner) => ValueRef::Real(*inner),
            Self::Text(inner) => ValueRef::Text(inner.as_bytes()),
            Self::Blob(inner) => ValueRef::Blob(inner.as_slice()),
        };
        Ok(ToSqlOutput::Borrowed(borrowed))
    }
}

fn non_empty_env(key: &str) -> Option<String> {
    match std::env::var(key) {
        Ok(value) if !value.trim().is_empty() => Some(value),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Every test touching the environment lives in this one function: test
    // threads share the process environment and would race each other.
    #[tokio::test]
    async fn backend_resolution_and_local_queries_follow_env() {
        unsafe { std::env::remove_var(TURSO_URL_ENV) };
        unsafe { std::env::remove_var(TURSO_TOKEN_ENV) };
        unsafe { std::env::remove_var(DATABASE_URL_ENV) };

        // No Turso, no DATABASE_URL: the documented default file.
        assert_eq!(
            Backend::resolve().unwrap(),
            Backend::Sqlite {
                path: PathBuf::from(DEFAULT_SQLITE_PATH)
            }
        );

        // No Turso, DATABASE_URL set: that SQLite file, query options stripped.
        unsafe { std::env::set_var(DATABASE_URL_ENV, "sqlite://storage/app/database.sqlite?mode=rwc") };
        assert_eq!(
            Backend::resolve().unwrap(),
            Backend::Sqlite {
                path: PathBuf::from("storage/app/database.sqlite")
            }
        );

        // Turso URL set: Turso wins and the token travels with it.
        unsafe { std::env::set_var(TURSO_URL_ENV, "libsql://portfolio-shayan.turso.io") };
        unsafe { std::env::set_var(TURSO_TOKEN_ENV, "test-only-not-a-real-token") };
        assert_eq!(
            Backend::resolve().unwrap(),
            Backend::Turso {
                url: "libsql://portfolio-shayan.turso.io".to_owned(),
                token: Some("test-only-not-a-real-token".to_owned()),
            }
        );

        // Empty token counts as absent so local `turso dev` servers work.
        unsafe { std::env::set_var(TURSO_TOKEN_ENV, "   ") };
        assert_eq!(
            Backend::resolve().unwrap(),
            Backend::Turso {
                url: "libsql://portfolio-shayan.turso.io".to_owned(),
                token: None
            }
        );

        // New-engine turso:// databases are rejected with a clear error.
        unsafe { std::env::set_var(TURSO_URL_ENV, "turso://portfolio-shayan.turso.io") };
        let error = Backend::resolve().unwrap_err().to_string();
        assert!(error.contains("turso://"), "unexpected error: {error}");

        // Plain garbage is rejected too.
        unsafe { std::env::set_var(TURSO_URL_ENV, "not-a-url") };
        assert!(Backend::resolve().is_err());

        // Restore the values CI and local development expect, then exercise
        // the fallback end to end: write, read, delete through the public API.
        unsafe { std::env::remove_var(TURSO_URL_ENV) };
        unsafe { std::env::remove_var(TURSO_TOKEN_ENV) };
        unsafe { std::env::set_var(DATABASE_URL_ENV, "sqlite://storage/app/database.sqlite?mode=rwc") };
        assert!(matches!(Backend::resolve().unwrap(), Backend::Sqlite { .. }));

        let dir = std::env::temp_dir().join(format!("portfolio-db-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        unsafe { std::env::set_var(DATABASE_URL_ENV, format!("sqlite://{}/test.sqlite", dir.display())) };

        execute("CREATE TABLE notes (id INTEGER PRIMARY KEY, body TEXT NOT NULL)", &[])
            .await
            .unwrap();
        let inserted = execute("INSERT INTO notes (body) VALUES (?)", &[Value::text("hello")])
            .await
            .unwrap();
        assert_eq!(inserted, 1);

        let rows = query("SELECT id, body FROM notes", &[]).await.unwrap();
        assert_eq!(rows, vec![vec![Value::Integer(1), Value::text("hello")]]);

        let bound = query("SELECT body FROM notes WHERE id = ?", &[Value::int(1)])
            .await
            .unwrap();
        assert_eq!(bound, vec![vec![Value::text("hello")]]);

        let deleted = execute("DELETE FROM notes", &[]).await.unwrap();
        assert_eq!(deleted, 1);
        assert!(query("SELECT id FROM notes", &[]).await.unwrap().is_empty());

        std::fs::remove_dir_all(&dir).ok();
        unsafe { std::env::remove_var(DATABASE_URL_ENV) };
    }

    // Smoke test against a real Turso database; runs only when both smoke
    // variables are exported, so CI and local `cargo test` skip it silently.
    #[tokio::test]
    async fn turso_remote_connect() {
        let Ok(url) = std::env::var("PORTFOLIO_TURSO_SMOKE_URL") else {
            eprintln!("skipping turso_remote_connect: PORTFOLIO_TURSO_SMOKE_URL is not set");
            return;
        };
        let token = std::env::var("PORTFOLIO_TURSO_SMOKE_TOKEN").unwrap_or_default();
        let database = Builder::new_remote(url, token).build().await.unwrap();
        let connection = database.connect().unwrap();
        let mut rows = connection.query("SELECT 1", ()).await.unwrap();
        let one: i64 = rows.next().await.unwrap().unwrap().get(0).unwrap();
        assert_eq!(one, 1);
    }
}
