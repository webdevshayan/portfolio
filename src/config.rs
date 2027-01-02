// Runtime configuration. Secrets are read from the environment only and are
// never logged, never written to disk, and never committed.
//
// Production: TURSO_DATABASE_URL (libsql://...) + TURSO_AUTH_TOKEN set -> remote Turso.
// Development: neither set -> the quote store fails closed unless QUOTE_LOCAL_FILE=1
// explicitly opts in to the append-only JSONL file (DEV_DATABASE_PATH or data/dev.db).
#[derive(Debug, Clone)]
pub struct DbConfig {
    pub turso_url: Option<String>,
    pub turso_token: Option<String>,
    pub dev_path: String,
    /// Explicit opt-in to the local JSONL store (QUOTE_LOCAL_FILE=1). Without
    /// it an environment without Turso credentials has no usable store: quote
    /// submissions fail closed instead of silently landing in /tmp on a
    /// serverless instance, where they vanish with it.
    pub local_file: bool,
}

impl DbConfig {
    pub fn from_env() -> Self {
        let var = |k: &str| std::env::var(k).ok().filter(|v| !v.trim().is_empty());
        Self {
            turso_url: var("TURSO_DATABASE_URL"),
            turso_token: var("TURSO_AUTH_TOKEN"),
            dev_path: var("DEV_DATABASE_PATH").unwrap_or_else(|| "data/dev.db".to_string()),
            local_file: std::env::var("QUOTE_LOCAL_FILE").as_deref() == Ok("1"),
        }
    }

    pub fn is_remote(&self) -> bool {
        self.turso_url.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Safe: these tests only read/write QUOTE_LOCAL_FILE, which no other test
    // in this binary consults (integration tests run in their own processes).
    #[test]
    fn the_local_store_is_an_explicit_opt_in() {
        unsafe { std::env::remove_var("QUOTE_LOCAL_FILE") };
        assert!(!DbConfig::from_env().local_file, "unset means no opt-in");
        unsafe { std::env::set_var("QUOTE_LOCAL_FILE", "1") };
        assert!(DbConfig::from_env().local_file, "=1 opts in");
        unsafe { std::env::set_var("QUOTE_LOCAL_FILE", "0") };
        assert!(!DbConfig::from_env().local_file, "only 1 opts in");
        unsafe { std::env::remove_var("QUOTE_LOCAL_FILE") };
    }
}
