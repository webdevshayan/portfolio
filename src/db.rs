// Database access, one handle, two modes:
//   - Turso (libSQL) over Hrana-v2 HTTP in production: TURSO_DATABASE_URL + TURSO_AUTH_TOKEN
//   - append-only JSONL file in development: DEV_DATABASE_PATH
// The remote client speaks Turso's Hrana v2 JSON protocol directly through
// reqwest, which rides the rustls 0.23 stack the framework already ships and
// provisions (aws-lc-rs provider installed at Application build time). The
// libsql crate this replaces pins hyper-rustls 0.25 -> rustls 0.22, which
// Dependabot flags and no release fixes; removing it cleared all eight alerts.
use crate::config::DbConfig;
use serde::Deserialize;
use serde_json::json;
use std::path::PathBuf;
use std::time::Duration;

pub const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS quote_submissions (\
id INTEGER PRIMARY KEY AUTOINCREMENT, \
name TEXT NOT NULL, \
contact TEXT NOT NULL, \
subject TEXT NOT NULL, \
reply_via TEXT NOT NULL, \
body TEXT NOT NULL DEFAULT '', \
source TEXT NOT NULL DEFAULT '', \
created_at TEXT NOT NULL DEFAULT (datetime('now')))";

/// Fail-closed error when no quote store is configured: neither Turso
/// credentials nor the explicit QUOTE_LOCAL_FILE=1 opt-in.
pub const NO_STORE_CONFIGURED: &str = "no quote store configured: set TURSO_DATABASE_URL and TURSO_AUTH_TOKEN, or opt in to the local JSONL store with QUOTE_LOCAL_FILE=1";

/// Any database failure, as a plain message.
#[derive(Debug)]
pub struct DbError(pub String);

impl std::fmt::Display for DbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for DbError {}

impl From<std::io::Error> for DbError {
    fn from(e: std::io::Error) -> Self {
        DbError(e.to_string())
    }
}

pub type DbResult<T> = Result<T, DbError>;

/// Turso hands out `libsql://` URLs, but the Hrana HTTP API lives on plain
/// HTTPS at the same host. Translate the wire schemes; leave real http(s)
/// untouched.
fn to_http_url(url: &str) -> String {
    let trimmed = url.trim_end_matches('/');
    if let Some(rest) = trimmed.strip_prefix("libsql://") {
        format!("https://{rest}")
    } else if let Some(rest) = trimmed.strip_prefix("wss://") {
        format!("https://{rest}")
    } else if let Some(rest) = trimmed.strip_prefix("ws://") {
        format!("http://{rest}")
    } else {
        trimmed.to_string()
    }
}

/// Database handle. Same two modes the libsql build had, one enum.
#[derive(Clone)]
pub enum Db {
    /// Production: remote Turso over Hrana-v2 JSON.
    Remote(Turso),
    /// Development: append-only JSONL file.
    Local(PathBuf),
}

#[derive(Clone)]
pub struct Turso {
    url: String,
    token: String,
    http: reqwest::Client,
}

impl Db {
    pub async fn connect(cfg: &DbConfig) -> DbResult<Db> {
        match (cfg.turso_url.clone(), cfg.turso_token.clone()) {
            // Production: remote Turso. Both URL and token are required.
            (Some(url), Some(token)) => {
                let http = reqwest::Client::builder()
                    .timeout(Duration::from_secs(10))
                    .build()
                    .map_err(|e| DbError(format!("http client: {e}")))?;
                let db = Db::Remote(Turso {
                    url: to_http_url(&url),
                    token,
                    http,
                });
                db.migrate().await?;
                Ok(db)
            }
            // An environment without Turso credentials has no durable store:
            // a serverless filesystem is read-only, so submissions would land
            // in /tmp and vanish with the instance. Fail closed - the quote
            // form answers with its error redirect and nothing is persisted -
            // unless QUOTE_LOCAL_FILE=1 explicitly opts in to the local file
            // store (the documented development workflow).
            _ if !cfg.local_file => Err(DbError(NO_STORE_CONFIGURED.into())),
            // Explicit opt-in (QUOTE_LOCAL_FILE=1): append-only JSONL file.
            // Serverless filesystems expose a read-only image, so when the
            // configured path cannot be opened the store falls back to /tmp -
            // submissions live there for the instance's lifetime.
            _ => {
                let path = PathBuf::from(&cfg.dev_path);
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let usable = if std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&path)
                    .is_ok()
                {
                    path
                } else {
                    let fallback = std::env::temp_dir().join("portfolio-quotes.jsonl");
                    std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open(&fallback)
                        .map_err(|e| DbError(format!("no writable store: {e}")))?;
                    fallback
                };
                let db = Db::Local(usable);
                db.migrate().await?;
                Ok(db)
            }
        }
    }

    /// Idempotent migration. Remote: the CREATE TABLE IF NOT EXISTS runs as a
    /// Hrana execute. Local: the JSONL store is schemaless, so a touch only.
    pub async fn migrate(&self) -> DbResult<()> {
        match self {
            Db::Remote(_) => {
                self.pipeline(&[(SCHEMA, Vec::new(), false)]).await?;
                Ok(())
            }
            Db::Local(path) => {
                std::fs::OpenOptions::new().create(true).append(true).open(path)?;
                Ok(())
            }
        }
    }

    /// Ping used by the /up health endpoint. Remote: `SELECT 1` must come
    /// back with a row. Local: an openable append handle proves the store.
    pub async fn ping(&self) -> DbResult<()> {
        match self {
            Db::Remote(_) => {
                let results = self.pipeline(&[("SELECT 1", Vec::new(), true)]).await?;
                match results.into_iter().next() {
                    Some(result) if !result.rows.is_empty() => Ok(()),
                    Some(result) => Err(DbError(format!(
                        "ping returned no rows (affected {})",
                        result.affected_row_count
                    ))),
                    None => Err(DbError("ping got no result".into())),
                }
            }
            Db::Local(path) => {
                std::fs::OpenOptions::new().create(true).append(true).open(path)?;
                Ok(())
            }
        }
    }

    /// Persist a quote row. Remote: parameterized INSERT through Hrana;
    /// local: one JSON line appended to the store. Returns rows affected.
    pub async fn insert_quote(&self, q: &crate::models::QuoteSubmission) -> DbResult<u64> {
        match self {
            Db::Remote(_) => {
                let results = self
                    .pipeline(&[(
                        "INSERT INTO quote_submissions (name, contact, subject, reply_via, body, source) \
                         VALUES (?, ?, ?, ?, ?, ?)",
                        vec![
                            q.name.clone(),
                            q.contact.clone(),
                            q.subject.clone(),
                            q.reply_via.clone(),
                            q.body.clone(),
                            q.source.clone(),
                        ],
                        false,
                    )])
                    .await?;
                match results.into_iter().next() {
                    Some(result) => Ok(result.affected_row_count),
                    None => Err(DbError("insert got no result".into())),
                }
            }
            Db::Local(path) => {
                use std::io::Write;
                let created_at = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or_default();
                let line = json!({
                    "name": q.name,
                    "contact": q.contact,
                    "subject": q.subject,
                    "reply_via": q.reply_via,
                    "body": q.body,
                    "source": q.source,
                    "created_at": created_at,
                });
                let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
                writeln!(f, "{line}")?;
                Ok(1)
            }
        }
    }

    /// Count stored quotes. Remote: SELECT COUNT(*); local: line count.
    pub async fn count_quotes(&self) -> DbResult<i64> {
        match self {
            Db::Remote(_) => {
                let results = self
                    .pipeline(&[("SELECT COUNT(*) FROM quote_submissions", Vec::new(), true)])
                    .await?;
                let result = results
                    .into_iter()
                    .next()
                    .ok_or_else(|| DbError("count got no result".into()))?;
                let cell = result
                    .rows
                    .into_iter()
                    .next()
                    .and_then(|row| row.into_iter().next())
                    .ok_or_else(|| DbError("count returned no row".into()))?;
                cell.as_i64()
                    .ok_or_else(|| DbError("count value is not an integer".into()))
            }
            Db::Local(path) => {
                let contents = std::fs::read_to_string(path).unwrap_or_default();
                Ok(contents.lines().filter(|l| !l.trim().is_empty()).count() as i64)
            }
        }
    }

    /// One Hrana v2 pipeline round trip: execute each `(sql, text args,
    /// want_rows)` statement in order, then close the stream. Returns the
    /// execute results in request order.
    async fn pipeline(&self, stmts: &[(&str, Vec<String>, bool)]) -> DbResult<Vec<StmtResult>> {
        let turso = match self {
            Db::Remote(t) => t,
            Db::Local(_) => return Err(DbError("local store has no Hrana pipeline".into())),
        };

        let mut requests = Vec::with_capacity(stmts.len() + 1);
        for (sql, args, want_rows) in stmts {
            requests.push(json!({
                "type": "execute",
                "stmt": {
                    "sql": sql,
                    "args": args
                        .iter()
                        .map(|a| json!({ "type": "text", "value": a }))
                        .collect::<Vec<_>>(),
                    "want_rows": want_rows,
                }
            }));
        }
        requests.push(json!({ "type": "close" }));

        let resp = turso
            .http
            .post(format!("{}/v2/pipeline", turso.url))
            .bearer_auth(&turso.token)
            .json(&json!({ "requests": requests }))
            .send()
            .await
            .map_err(|e| DbError(format!("turso request: {e}")))?;
        let status = resp.status();
        let text = resp.text().await.map_err(|e| DbError(format!("turso body: {e}")))?;
        if !status.is_success() {
            let snippet: String = text.chars().take(300).collect();
            return Err(DbError(format!("turso http {status}: {snippet}")));
        }

        let parsed: PipelineResp = serde_json::from_str(&text).map_err(|e| DbError(format!("turso json: {e}")))?;
        let mut out = Vec::new();
        for result in parsed.results {
            match result {
                StreamResult::Ok { response } => match response {
                    StreamResponse::Execute { result } => out.push(result),
                    StreamResponse::Close { .. } => {}
                    StreamResponse::Other => return Err(DbError("turso: unexpected response type".into())),
                },
                StreamResult::Error { error } => {
                    return Err(DbError(format!(
                        "turso hrana: {}",
                        error.and_then(|e| e.message).unwrap_or_else(|| "unknown error".into())
                    )));
                }
                StreamResult::Other => return Err(DbError("turso: unexpected result".into())),
            }
        }
        Ok(out)
    }
}

// --- Hrana v2 wire types (the subset this client speaks). -------------------

#[derive(Deserialize)]
struct PipelineResp {
    #[serde(default)]
    results: Vec<StreamResult>,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum StreamResult {
    Ok {
        response: StreamResponse,
    },
    Error {
        #[serde(default)]
        error: Option<HranaError>,
    },
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum StreamResponse {
    Execute {
        result: StmtResult,
    },
    /// CloseStreamResp has no payload we need; serde skips unknown fields.
    Close {},
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
struct HranaError {
    #[serde(default)]
    message: Option<String>,
}

#[derive(Deserialize)]
struct StmtResult {
    #[serde(default)]
    rows: Vec<Vec<HVal>>,
    #[serde(default)]
    affected_row_count: u64,
}

/// A Hrana cell. Integers arrive as strings on the wire (i64-safe JSON), so
/// the value field stays a `serde_json::Value` and coercion happens here.
/// Float/Blob cells are parsed for wire-completeness but never read.
#[allow(dead_code)]
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum HVal {
    Null,
    Integer {
        value: serde_json::Value,
    },
    Float {
        value: serde_json::Value,
    },
    Text {
        value: String,
    },
    Blob {
        value: serde_json::Value,
    },
    #[serde(other)]
    Other,
}

impl HVal {
    fn as_i64(&self) -> Option<i64> {
        match self {
            HVal::Integer { value } => match value {
                serde_json::Value::String(s) => s.parse().ok(),
                serde_json::Value::Number(n) => n.as_i64(),
                _ => None,
            },
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::QuoteSubmission;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// A minimal mock of Turso's /v2/pipeline: listens on loopback and
    /// answers each HTTP request with the next canned body.
    fn serve(responses: Vec<&'static str>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        std::thread::spawn(move || {
            let mut it = responses.into_iter();
            for stream in listener.incoming() {
                let Ok(mut s) = stream else { break };
                let Some(body) = it.next() else { break };
                let mut buf: Vec<u8> = Vec::new();
                let mut tmp = [0u8; 4096];
                loop {
                    match s.read(&mut tmp) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => buf.extend_from_slice(&tmp[..n]),
                    }
                    let t = String::from_utf8_lossy(&buf);
                    if t.contains("\r\n\r\n") {
                        break;
                    }
                }
                let t = String::from_utf8_lossy(&buf).into_owned();
                let headers_end = t.find("\r\n\r\n").map(|i| i + 4).unwrap_or(t.len());
                let content_length: usize = t[..headers_end]
                    .to_ascii_lowercase()
                    .split("\r\n")
                    .find_map(|l| l.strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0)))
                    .unwrap_or(0);
                while buf.len() < headers_end + content_length {
                    match s.read(&mut tmp) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => buf.extend_from_slice(&tmp[..n]),
                    }
                }
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = s.write_all(resp.as_bytes());
                let _ = s.flush();
            }
        });
        format!("http://{addr}")
    }

    /// The framework installs the aws-lc-rs provider when it builds the
    /// Application; unit tests build a bare reqwest client, so install it
    /// here (idempotent - a second install is simply refused).
    fn remote(url: String) -> Db {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        Db::Remote(Turso {
            url,
            token: "t".into(),
            http: reqwest::Client::new(),
        })
    }

    fn sample() -> QuoteSubmission {
        QuoteSubmission {
            name: "Hamza Tariq".into(),
            contact: "hamza@example.com".into(),
            subject: "Scope: Business Landing Page ($380)".into(),
            reply_via: "WhatsApp".into(),
            body: "Need a landing page".into(),
            source: "/quote".into(),
        }
    }

    #[tokio::test]
    async fn connect_fails_closed_without_the_local_store_opt_in() {
        let path = std::env::temp_dir().join(format!("pf-fail-closed-{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let cfg = DbConfig {
            turso_url: None,
            turso_token: None,
            dev_path: path.to_string_lossy().to_string(),
            local_file: false,
        };
        let err = match Db::connect(&cfg).await {
            Ok(_) => panic!("connecting without a configured store must fail"),
            Err(err) => err,
        };
        assert!(err.0.contains("QUOTE_LOCAL_FILE"), "err: {err}");
        assert!(!path.exists(), "no store file may be created");
    }

    #[tokio::test]
    async fn connect_falls_back_to_temp_when_the_path_is_unwritable() {
        // /dev/null is a file, so anything "under" it fails to open.
        let cfg = DbConfig {
            turso_url: None,
            turso_token: None,
            dev_path: "/dev/null/quotes.jsonl".to_string(),
            local_file: true,
        };
        match Db::connect(&cfg).await.expect("connect") {
            Db::Local(path) => {
                assert!(
                    path.starts_with(std::env::temp_dir()),
                    "expected the /tmp fallback, got {path:?}"
                );
            }
            other => match other {
                Db::Local(_) => panic!("expected the /tmp fallback, got the configured path"),
                Db::Remote(_) => panic!("expected local mode, got remote"),
            },
        }
    }

    #[test]
    fn scheme_normalization() {
        assert_eq!(to_http_url("libsql://db-org.turso.io"), "https://db-org.turso.io");
        assert_eq!(to_http_url("libsql://db-org.turso.io/"), "https://db-org.turso.io");
        assert_eq!(to_http_url("https://db.example.com/"), "https://db.example.com");
        assert_eq!(to_http_url("http://127.0.0.1:8080/"), "http://127.0.0.1:8080");
    }

    #[tokio::test]
    async fn remote_insert_returns_affected_count() {
        let url = serve(vec![
            r#"{"results":[{"type":"ok","response":{"type":"execute","result":{"cols":[],"rows":[],"affected_row_count":1,"last_insert_rowid":null}}},{"type":"ok","response":{"type":"close","result":{}}}]}"#,
        ]);
        let db = remote(url);
        assert_eq!(db.insert_quote(&sample()).await.unwrap(), 1);
    }

    #[tokio::test]
    async fn remote_count_parses_the_integer_cell() {
        let url = serve(vec![
            r#"{"results":[{"type":"ok","response":{"type":"execute","result":{"cols":[{"name":"count(*)"}],"rows":[[{"type":"integer","value":"7"}]],"affected_row_count":0,"last_insert_rowid":null}}},{"type":"ok","response":{"type":"close","result":{}}}]}"#,
        ]);
        let db = remote(url);
        assert_eq!(db.count_quotes().await.unwrap(), 7);
    }

    #[tokio::test]
    async fn hrana_errors_surface_as_db_errors() {
        let url = serve(vec![
            r#"{"results":[{"type":"error","error":{"message":"no such table: quote_submissions"}}]}"#,
        ]);
        let db = remote(url);
        let err = db.insert_quote(&sample()).await.expect_err("must fail");
        assert!(err.0.contains("no such table"), "err: {err}");
    }

    #[tokio::test]
    async fn malformed_bodies_surface_as_db_errors() {
        let url = serve(vec![r#"<html>not json</html>"#]);
        let db = remote(url);
        let err = db.count_quotes().await.expect_err("must fail");
        assert!(err.0.contains("turso json"), "err: {err}");
    }

    #[tokio::test]
    async fn local_store_round_trips() {
        let path = std::env::temp_dir().join(format!("pf-db-local-{}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let db = Db::Local(path.clone());
        assert_eq!(db.count_quotes().await.unwrap(), 0);
        assert_eq!(db.insert_quote(&sample()).await.unwrap(), 1);
        assert_eq!(db.insert_quote(&sample()).await.unwrap(), 1);
        assert_eq!(db.count_quotes().await.unwrap(), 2);
        db.ping().await.expect("ping");
        let _ = std::fs::remove_file(&path);
    }
}
