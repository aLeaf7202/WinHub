use rusqlite::Connection;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct Database {
    pub path: PathBuf,
    pub conn: Mutex<Connection>,
}

/// Resolves `%LOCALAPPDATA%\WinHub\winhub.db` (with fallback to current dir if unset).
pub fn resolve_db_path() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("WinHub").join("winhub.db")
}

impl Database {
    pub fn init() -> Result<Self, String> {
        let path = resolve_db_path();
        Self::open_at(&path)
    }

    pub fn open_at(path: &Path) -> Result<Self, String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create DB directory: {e}"))?;
        }

        let conn =
            Connection::open(path).map_err(|e| format!("Failed to open SQLite database: {e}"))?;

        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;",
        )
        .map_err(|e| format!("Failed to configure SQLite PRAGMAs: {e}"))?;

        run_migrations(&conn)?;

        Ok(Self {
            path: path.to_path_buf(),
            conn: Mutex::new(conn),
        })
    }

    pub fn journal_mode(&self) -> Result<String, String> {
        let conn = self
            .conn
            .lock()
            .map_err(|e| format!("Database lock error: {e}"))?;
        conn.query_row("PRAGMA journal_mode;", [], |row| row.get::<_, String>(0))
            .map_err(|e| format!("Failed to query journal_mode: {e}"))
    }
}

fn run_migrations(conn: &Connection) -> Result<(), String> {
    let current_version: i32 = conn
        .query_row("PRAGMA user_version;", [], |row| row.get(0))
        .map_err(|e| format!("Failed to read user_version: {e}"))?;

    if current_version < 1 {
        conn.execute_batch(
            "BEGIN;
             CREATE TABLE IF NOT EXISTS settings (
                 key TEXT PRIMARY KEY,
                 value TEXT NOT NULL,
                 updated_at INTEGER NOT NULL DEFAULT (unixepoch())
             );
             INSERT OR IGNORE INTO settings (key, value) VALUES ('schema_version', '1');
             PRAGMA user_version = 1;
             COMMIT;",
        )
        .map_err(|e| format!("Migration v1 failed: {e}"))?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initializes_wal_and_runs_v1_migration() {
        let temp_dir = std::env::temp_dir().join(format!("winhub_test_{}", std::process::id()));
        let db_file = temp_dir.join("winhub.db");

        let db = Database::open_at(&db_file).expect("should open temp db");
        let mode = db.journal_mode().expect("should read journal_mode");
        assert_eq!(mode.to_lowercase(), "wal");

        let schema_ver: String = db
            .conn
            .lock()
            .unwrap()
            .query_row(
                "SELECT value FROM settings WHERE key = 'schema_version'",
                [],
                |row| row.get(0),
            )
            .expect("settings table should have schema_version");
        assert_eq!(schema_ver, "1");

        drop(db);
        let _ = fs::remove_dir_all(&temp_dir);
    }
}
