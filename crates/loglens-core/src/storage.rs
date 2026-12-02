use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: i64,
    pub file_path: String,
    pub line_number: u64,
    pub note: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedFilter {
    pub id: i64,
    pub name: String,
    pub query: String,
    pub mode: String,
}

/// Local SQLite store for sessions, bookmarks, saved filters, and search history.
pub struct LocalStore {
    conn: Connection,
}

impl LocalStore {
    pub fn open(db_path: &Path) -> rusqlite::Result<Self> {
        if let Some(parent) = db_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = Connection::open(db_path)?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS bookmarks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                file_path TEXT NOT NULL,
                line_number INTEGER NOT NULL,
                note TEXT NOT NULL DEFAULT '',
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                UNIQUE(file_path, line_number)
            );
            CREATE TABLE IF NOT EXISTS saved_filters (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                query TEXT NOT NULL,
                mode TEXT NOT NULL DEFAULT 'query'
            );
            CREATE TABLE IF NOT EXISTS search_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                query TEXT NOT NULL,
                mode TEXT NOT NULL,
                used_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            CREATE TABLE IF NOT EXISTS session_files (
                file_path TEXT PRIMARY KEY,
                last_opened_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            ",
        )?;
        Ok(Self { conn })
    }

    pub fn add_bookmark(&self, file_path: &str, line_number: u64, note: &str) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO bookmarks (file_path, line_number, note) VALUES (?1, ?2, ?3)
             ON CONFLICT(file_path, line_number) DO UPDATE SET note = excluded.note",
            params![file_path, line_number as i64, note],
        )?;
        Ok(())
    }

    pub fn remove_bookmark(&self, file_path: &str, line_number: u64) -> rusqlite::Result<()> {
        self.conn.execute(
            "DELETE FROM bookmarks WHERE file_path = ?1 AND line_number = ?2",
            params![file_path, line_number as i64],
        )?;
        Ok(())
    }

    pub fn list_bookmarks(&self, file_path: &str) -> rusqlite::Result<Vec<Bookmark>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, file_path, line_number, note, created_at FROM bookmarks WHERE file_path = ?1 ORDER BY line_number ASC",
        )?;
        let rows = stmt.query_map(params![file_path], |row| {
            Ok(Bookmark {
                id: row.get(0)?,
                file_path: row.get(1)?,
                line_number: row.get::<_, i64>(2)? as u64,
                note: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;
        rows.collect()
    }

    pub fn save_filter(&self, name: &str, query: &str, mode: &str) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO saved_filters (name, query, mode) VALUES (?1, ?2, ?3)
             ON CONFLICT(name) DO UPDATE SET query = excluded.query, mode = excluded.mode",
            params![name, query, mode],
        )?;
        Ok(())
    }

    pub fn list_filters(&self) -> rusqlite::Result<Vec<SavedFilter>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, query, mode FROM saved_filters ORDER BY name ASC")?;
        let rows = stmt.query_map([], |row| {
            Ok(SavedFilter {
                id: row.get(0)?,
                name: row.get(1)?,
                query: row.get(2)?,
                mode: row.get(3)?,
            })
        })?;
        rows.collect()
    }

    pub fn record_search(&self, query: &str, mode: &str) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO search_history (query, mode) VALUES (?1, ?2)",
            params![query, mode],
        )?;
        Ok(())
    }

    pub fn record_session_file(&self, file_path: &str) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO session_files (file_path, last_opened_at) VALUES (?1, datetime('now'))
             ON CONFLICT(file_path) DO UPDATE SET last_opened_at = datetime('now')",
            params![file_path],
        )?;
        Ok(())
    }

    pub fn list_recent_files(&self, limit: usize) -> rusqlite::Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT file_path FROM session_files ORDER BY last_opened_at DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit as i64], |row| row.get(0))?;
        rows.collect()
    }
}
