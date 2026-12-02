use crate::models::{mask_api_key, ApiKeyRecord, DashboardSummary, ProviderKind, UsageSnapshot};
use rusqlite::{params, Connection};
use std::path::Path;

pub struct ApiStore {
    conn: Connection,
}

impl ApiStore {
    pub fn open(db_path: &Path) -> rusqlite::Result<Self> {
        if let Some(parent) = db_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let conn = Connection::open(db_path)?;
        conn.execute_batch(
            "
            PRAGMA foreign_keys = ON;
            CREATE TABLE IF NOT EXISTS api_keys (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                provider TEXT NOT NULL,
                secret_key TEXT NOT NULL,
                base_url TEXT,
                status TEXT NOT NULL DEFAULT 'pending',
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                last_checked_at TEXT
            );
            CREATE TABLE IF NOT EXISTS usage_snapshots (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                key_id INTEGER NOT NULL REFERENCES api_keys(id) ON DELETE CASCADE,
                status_code INTEGER NOT NULL,
                latency_ms INTEGER NOT NULL,
                rate_limit_limit INTEGER,
                rate_limit_remaining INTEGER,
                rate_limit_reset TEXT,
                quota_used_label TEXT,
                account_info TEXT,
                raw_summary TEXT NOT NULL,
                checked_at TEXT NOT NULL DEFAULT (datetime('now'))
            );
            ",
        )?;
        Ok(Self { conn })
    }

    pub fn add_key(
        &self,
        name: &str,
        provider: ProviderKind,
        secret_key: &str,
        base_url: Option<&str>,
    ) -> rusqlite::Result<i64> {
        self.conn.execute(
            "INSERT INTO api_keys (name, provider, secret_key, base_url) VALUES (?1, ?2, ?3, ?4)",
            params![name, provider.as_str(), secret_key, base_url],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn delete_key(&self, id: i64) -> rusqlite::Result<()> {
        self.conn
            .execute("DELETE FROM api_keys WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn get_key_credentials(
        &self,
        id: i64,
    ) -> rusqlite::Result<Option<(ProviderKind, String, Option<String>)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT provider, secret_key, base_url FROM api_keys WHERE id = ?1")?;
        let mut rows = stmt.query(params![id])?;
        if let Some(row) = rows.next()? {
            let prov: String = row.get(0)?;
            let secret: String = row.get(1)?;
            let base_url: Option<String> = row.get(2)?;
            Ok(Some((ProviderKind::from_provider_str(&prov), secret, base_url)))
        } else {
            Ok(None)
        }
    }

    pub fn list_key_ids(&self) -> rusqlite::Result<Vec<i64>> {
        let mut stmt = self.conn.prepare("SELECT id FROM api_keys ORDER BY id ASC")?;
        let rows = stmt.query_map([], |row| row.get(0))?;
        rows.collect()
    }

    pub fn record_usage(
        &self,
        key_id: i64,
        status: &str,
        snap: &UsageSnapshot,
    ) -> rusqlite::Result<()> {
        self.conn.execute(
            "UPDATE api_keys SET status = ?1, last_checked_at = datetime('now') WHERE id = ?2",
            params![status, key_id],
        )?;
        self.conn.execute(
            "INSERT INTO usage_snapshots (
                key_id, status_code, latency_ms, rate_limit_limit, rate_limit_remaining,
                rate_limit_reset, quota_used_label, account_info, raw_summary
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                key_id,
                snap.status_code as i64,
                snap.latency_ms as i64,
                snap.rate_limit_limit.map(|v| v as i64),
                snap.rate_limit_remaining.map(|v| v as i64),
                snap.rate_limit_reset,
                snap.quota_used_label,
                snap.account_info,
                snap.raw_summary,
            ],
        )?;
        Ok(())
    }

    pub fn list_keys(&self) -> rusqlite::Result<Vec<ApiKeyRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, provider, secret_key, base_url, status, created_at, last_checked_at
             FROM api_keys ORDER BY id DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let id: i64 = row.get(0)?;
            let prov_str: String = row.get(2)?;
            let secret: String = row.get(3)?;
            Ok(ApiKeyRecord {
                id,
                name: row.get(1)?,
                provider: ProviderKind::from_provider_str(&prov_str),
                masked_key: mask_api_key(&secret),
                base_url: row.get(4)?,
                status: row.get(5)?,
                created_at: row.get(6)?,
                last_checked_at: row.get(7)?,
                latest_usage: None,
            })
        })?;

        let mut list: Vec<ApiKeyRecord> = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        for rec in &mut list {
            rec.latest_usage = self.latest_usage_for_key(rec.id)?;
        }
        Ok(list)
    }

    fn latest_usage_for_key(&self, key_id: i64) -> rusqlite::Result<Option<UsageSnapshot>> {
        let mut hist = self.get_usage_history(key_id, 1)?;
        Ok(hist.pop())
    }

    pub fn get_usage_history(&self, key_id: i64, limit: usize) -> rusqlite::Result<Vec<UsageSnapshot>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, key_id, status_code, latency_ms, rate_limit_limit, rate_limit_remaining,
                    rate_limit_reset, quota_used_label, account_info, raw_summary, checked_at
             FROM usage_snapshots
             WHERE key_id = ?1
             ORDER BY id DESC
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![key_id, limit as i64], |row| {
            Ok(UsageSnapshot {
                id: row.get(0)?,
                key_id: row.get(1)?,
                status_code: row.get::<_, i64>(2)? as u16,
                latency_ms: row.get::<_, i64>(3)? as u64,
                rate_limit_limit: row.get::<_, Option<i64>>(4)?.map(|v| v as u64),
                rate_limit_remaining: row.get::<_, Option<i64>>(5)?.map(|v| v as u64),
                rate_limit_reset: row.get(6)?,
                quota_used_label: row.get(7)?,
                account_info: row.get(8)?,
                raw_summary: row.get(9)?,
                checked_at: row.get(10)?,
            })
        })?;
        rows.collect()
    }

    pub fn dashboard_summary(&self) -> rusqlite::Result<DashboardSummary> {
        let keys = self.list_keys()?;
        let total_keys = keys.len();
        let healthy_keys = keys.iter().filter(|k| k.status == "healthy").count();
        let rate_limited_keys = keys.iter().filter(|k| k.status == "rate_limited").count();
        let error_keys = keys
            .iter()
            .filter(|k| k.status == "invalid" || k.status == "error")
            .count();

        let total_checks: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM usage_snapshots",
            [],
            |r| r.get(0),
        )?;
        let avg_latency: f64 = self.conn.query_row(
            "SELECT COALESCE(AVG(latency_ms), 0) FROM usage_snapshots",
            [],
            |r| r.get(0),
        )?;

        Ok(DashboardSummary {
            total_keys,
            healthy_keys,
            rate_limited_keys,
            error_keys,
            total_checks: total_checks as u64,
            avg_latency_ms: avg_latency.round() as u64,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn masks_and_persists_keys() {
        let tmp = std::env::temp_dir().join("apipulse_test.db");
        let _ = std::fs::remove_file(&tmp);
        let store = ApiStore::open(&PathBuf::from(&tmp)).unwrap();
        let id = store
            .add_key("Prod OpenAI", ProviderKind::Openai, "sk-proj-1234567890abcd", None)
            .unwrap();
        let keys = store.list_keys().unwrap();
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].id, id);
        assert_eq!(keys[0].masked_key, "sk-p••••abcd");
        let _ = std::fs::remove_file(&tmp);
    }
}
