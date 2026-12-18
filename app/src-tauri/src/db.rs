use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection};

use crate::error::AppError;
use crate::models::{CleanItemOutcome, HistoryItemDto, HistoryRunDto, Safety};

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn default_path() -> PathBuf {
        let base = std::env::var("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir());
        base.join("SpaceWise").join("spacewise.db")
    }

    pub fn open_default() -> Result<Self, AppError> {
        Self::open(&Self::default_path())
    }

    pub fn open_in_memory() -> Result<Self, AppError> {
        let conn = Connection::open_in_memory()
            .map_err(|e| AppError::Internal(format!("SQLite memory init failed: {e}")))?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    pub fn open(path: &Path) -> Result<Self, AppError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)
            .map_err(|e| AppError::Internal(format!("SQLite open failed: {e}")))?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> Result<(), AppError> {
        self.conn
            .execute_batch(
                "
                CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );
                CREATE TABLE IF NOT EXISTS history (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    run_id TEXT NOT NULL,
                    ts INTEGER NOT NULL,
                    path TEXT NOT NULL,
                    size_on_disk INTEGER NOT NULL,
                    rule_id TEXT,
                    safety TEXT NOT NULL,
                    method TEXT NOT NULL,
                    status TEXT NOT NULL,
                    reason TEXT
                );
                CREATE INDEX IF NOT EXISTS idx_history_run_id ON history(run_id);
                CREATE INDEX IF NOT EXISTS idx_history_ts ON history(ts DESC);
                ",
            )
            .map_err(|e| AppError::Internal(format!("SQLite schema init failed: {e}")))?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, AppError> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM settings WHERE key = ?1")
            .map_err(|e| AppError::Internal(e.to_string()))?;
        let mut rows = stmt
            .query(params![key])
            .map_err(|e| AppError::Internal(e.to_string()))?;
        if let Some(row) = rows.next().map_err(|e| AppError::Internal(e.to_string()))? {
            let val: String = row.get(0).map_err(|e| AppError::Internal(e.to_string()))?;
            Ok(Some(val))
        } else {
            Ok(None)
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), AppError> {
        self.conn
            .execute(
                "INSERT INTO settings (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                params![key, value],
            )
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    pub fn record_history_run(
        &self,
        run_id: &str,
        ts: i64,
        outcomes: &[CleanItemOutcome],
    ) -> Result<(), AppError> {
        // One transaction per run: either the whole run is recorded or none of it.
        let tx = self
            .conn
            .unchecked_transaction()
            .map_err(|e| AppError::Internal(e.to_string()))?;
        {
            let mut stmt = tx
                .prepare(
                    "INSERT INTO history (run_id, ts, path, size_on_disk, rule_id, safety, method, status, reason)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                )
                .map_err(|e| AppError::Internal(e.to_string()))?;

            for out in outcomes {
                stmt.execute(params![
                    run_id,
                    ts,
                    out.path,
                    out.size_on_disk.min(i64::MAX as u64) as i64,
                    out.rule_id,
                    safety_to_str(out.safety),
                    out.method,
                    out.status,
                    out.reason,
                ])
                .map_err(|e| AppError::Internal(e.to_string()))?;
            }
        }
        tx.commit().map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(())
    }

    /// Returns the latest `limit` runs with ALL of their rows (never a truncated run).
    pub fn list_history_runs(&self, limit: usize) -> Result<Vec<HistoryRunDto>, AppError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT run_id, ts, path, size_on_disk, rule_id, safety, method, status, reason
                 FROM history
                 WHERE run_id IN (
                     SELECT run_id FROM history
                     GROUP BY run_id
                     ORDER BY MAX(ts) DESC, MAX(id) DESC
                     LIMIT ?1
                 )
                 ORDER BY ts DESC, id ASC",
            )
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let rows = stmt
            .query_map(params![limit as i64], |row| {
                let run_id: String = row.get(0)?;
                let ts: i64 = row.get(1)?;
                let path: String = row.get(2)?;
                let size_i64: i64 = row.get(3)?;
                let rule_id: Option<String> = row.get(4)?;
                let safety_str: String = row.get(5)?;
                let method: String = row.get(6)?;
                let status: String = row.get(7)?;
                let reason: Option<String> = row.get(8)?;
                Ok((
                    run_id,
                    ts,
                    HistoryItemDto {
                        path,
                        size_on_disk: size_i64.max(0) as u64,
                        rule_id,
                        safety: str_to_safety(&safety_str),
                        method,
                        status,
                        reason,
                    },
                ))
            })
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let mut grouped: BTreeMap<(i64, String), HistoryRunDto> = BTreeMap::new();
        for row_res in rows {
            let (run_id, ts, item) = row_res.map_err(|e| AppError::Internal(e.to_string()))?;
            let key = (-ts, run_id.clone());
            // A run's method never comes from a "blocked" row: default to recycle and switch to
            // permanent only when an item actually used permanent delete.
            let entry = grouped.entry(key).or_insert_with(|| HistoryRunDto {
                run_id,
                ts,
                item_count: 0,
                total_bytes: 0,
                method: "recycle".to_string(),
                items: Vec::new(),
            });
            if item.status == "cleaned" {
                entry.item_count += 1;
                entry.total_bytes = entry.total_bytes.saturating_add(item.size_on_disk);
            }
            if item.method == "permanent" {
                entry.method = "permanent_safe_only".to_string();
            }
            entry.items.push(item);
        }

        Ok(grouped.into_values().take(limit).collect())
    }
}

fn safety_to_str(s: Safety) -> &'static str {
    match s {
        Safety::Safe => "safe",
        Safety::Rebuildable => "rebuildable",
        Safety::Review => "review",
        Safety::NotRecommended => "not_recommended",
        Safety::Locked => "locked",
    }
}

fn str_to_safety(s: &str) -> Safety {
    match s {
        "safe" => Safety::Safe,
        "rebuildable" => Safety::Rebuildable,
        "not_recommended" => Safety::NotRecommended,
        "locked" => Safety::Locked,
        _ => Safety::Review,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sandbox::default_sandbox_root;

    #[test]
    fn test_sqlite_history_and_settings() {
        let db_path = default_sandbox_root().join("phase7-db-test.sqlite");
        let _ = fs::remove_file(&db_path);
        let db = Database::open(&db_path).expect("open sqlite");

        db.set_setting("language", "bn").expect("set setting");
        assert_eq!(db.get_setting("language").expect("get setting").as_deref(), Some("bn"));

        let outcomes = vec![CleanItemOutcome {
            item_id: 1,
            path: r"C:\Temp\a.tmp".to_string(),
            size_on_disk: 4096,
            safety: Safety::Safe,
            method: "recycle".to_string(),
            status: "cleaned".to_string(),
            reason: None,
            rule_id: Some("win.user_temp".to_string()),
        }];
        db.record_history_run("run-1", 1_700_000_000_000, &outcomes)
            .expect("record history");
        let runs = db.list_history_runs(10).expect("list history");
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].item_count, 1);
        assert_eq!(runs[0].total_bytes, 4096);

        drop(db);
        let _ = fs::remove_file(&db_path);
    }
}

#[cfg(test)]
mod history_tests {
    use super::*;

    fn outcome(path: &str, method: &str, status: &str) -> CleanItemOutcome {
        CleanItemOutcome {
            item_id: 1,
            path: path.to_string(),
            size_on_disk: 10,
            safety: Safety::Review,
            method: method.to_string(),
            status: status.to_string(),
            reason: None,
            rule_id: None,
        }
    }

    #[test]
    fn test_history_runs_are_never_truncated_and_method_ignores_blocked() {
        let db = Database::open_in_memory().expect("memory db");

        // One huge run (more rows than limit*50) followed by a newer small run.
        let big: Vec<CleanItemOutcome> = (0..120)
            .map(|i| outcome(&format!(r"C:\x\{i}.tmp"), "recycle", "cleaned"))
            .collect();
        db.record_history_run("run-big", 1_000, &big).expect("record big");

        let mixed = vec![
            outcome(r"C:\y\locked", "blocked", "skipped"),
            outcome(r"C:\y\a.tmp", "recycle", "cleaned"),
        ];
        db.record_history_run("run-mixed", 2_000, &mixed).expect("record mixed");

        let runs = db.list_history_runs(2).expect("list");
        assert_eq!(runs.len(), 2);
        assert_eq!(runs[0].run_id, "run-mixed");
        assert_eq!(runs[0].method, "recycle");
        assert_eq!(runs[0].item_count, 1);
        assert_eq!(runs[1].run_id, "run-big");
        assert_eq!(runs[1].items.len(), 120);
        assert_eq!(runs[1].item_count, 120);

        let only_latest = db.list_history_runs(1).expect("list 1");
        assert_eq!(only_latest.len(), 1);
        assert_eq!(only_latest[0].run_id, "run-mixed");
    }
}
