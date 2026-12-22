// Runtime configuration. Secrets are read from the environment only and are
// never logged, never written to disk, and never committed.
//
// Production: TURSO_DATABASE_URL (libsql://...) + TURSO_AUTH_TOKEN set -> remote Turso.
// Development: neither set (or DEV=1) -> local SQLite file (DEV_DATABASE_PATH or data/dev.db).
#[derive(Debug, Clone)]
pub struct DbConfig {
    pub turso_url: Option<String>,
    pub turso_token: Option<String>,
    pub dev_path: String,
}

impl DbConfig {
    pub fn from_env() -> Self {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
        Self {
            turso_url: var("TURSO_DATABASE_URL"),
            turso_token: var("TURSO_AUTH_TOKEN"),
            dev_path: var("DEV_DATABASE_PATH")
                .unwrap_or_else(|| "data/dev.db".to_string()),
        }
    }

    pub fn is_remote(&self) -> bool {
        self.turso_url.is_some()
    }
}
