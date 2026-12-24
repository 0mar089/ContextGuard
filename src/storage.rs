use anyhow::{Context, Result};
use rusqlite::{params, Connection};
use std::path::Path;

use crate::{AnalysisReport, Measurement, SessionReport};

#[derive(Debug, Clone, serde::Serialize)]
pub struct HistoryRow {
    pub session_id: String,
    pub agent: String,
    pub provider: String,
    pub model: String,
    pub project: Option<String>,
    pub started_at: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cached_input_tokens: u64,
    pub cost_usd: f64,
    pub cost_microusd: i64,
    pub priced: bool,
    pub pricing_source: Option<String>,
    pub utilization_percent: Option<f64>,
    pub measurement: String,
    pub source: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct AggregateRow {
    pub key: String,
    pub sessions: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cost_usd: f64,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct DatabaseStatus {
    pub schema_version: u32,
    pub sessions: u64,
    pub tracked_files: u64,
}

#[derive(Debug, Clone)]
pub struct IngestOffset {
    pub byte_offset: u64,
    pub pending: String,
    pub fingerprint: String,
}

pub struct HistoryStore {
    connection: Connection,
}

impl HistoryStore {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("creating history directory {}", parent.display()))?;
        }
        let mut connection = Connection::open(path)
            .with_context(|| format!("opening history database {}", path.display()))?;
        connection.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; CREATE TABLE IF NOT EXISTS schema_meta (key TEXT PRIMARY KEY, value TEXT NOT NULL); INSERT OR IGNORE INTO schema_meta(key, value) VALUES ('schema_version', '1');")?;
        let schema_version: u32 = connection
            .query_row(
                "SELECT value FROM schema_meta WHERE key = 'schema_version'",
                [],
                |row| row.get::<_, String>(0),
            )?
            .parse()
            .with_context(|| "invalid schema version in SQLite metadata")?;
        if schema_version > 3 {
            anyhow::bail!("unsupported ContextGuard database schema version {schema_version}; this binary supports up to version 3")
        }
        connection.execute_batch("CREATE TABLE IF NOT EXISTS sessions (session_key TEXT PRIMARY KEY, session_id TEXT NOT NULL, agent TEXT NOT NULL, provider TEXT NOT NULL, model TEXT NOT NULL, project TEXT, started_at TEXT NOT NULL, input_tokens INTEGER NOT NULL, output_tokens INTEGER NOT NULL, cached_input_tokens INTEGER NOT NULL, cost_usd REAL NOT NULL, cost_microusd INTEGER NOT NULL DEFAULT 0, priced INTEGER NOT NULL, pricing_source TEXT, utilization_percent REAL, measurement TEXT NOT NULL, source TEXT NOT NULL, observed_at TEXT NOT NULL); CREATE INDEX IF NOT EXISTS idx_sessions_started_at ON sessions(started_at); CREATE INDEX IF NOT EXISTS idx_sessions_provider_model ON sessions(provider, model); CREATE INDEX IF NOT EXISTS idx_sessions_project ON sessions(project); CREATE TABLE IF NOT EXISTS ingest_files (path TEXT PRIMARY KEY, size INTEGER NOT NULL, modified_ns INTEGER NOT NULL); CREATE TABLE IF NOT EXISTS ingest_offsets (path TEXT PRIMARY KEY, byte_offset INTEGER NOT NULL, pending TEXT NOT NULL, fingerprint TEXT NOT NULL DEFAULT ''); ")?;
        migrate_columns(&mut connection)?;
        Ok(Self { connection })
    }

    pub fn ingest(&mut self, report: &AnalysisReport) -> Result<usize> {
        let tx = self.connection.transaction()?;
        let mut count = 0;
        for item in &report.sessions {
            insert_session(&tx, item)?;
            count += 1;
        }
        tx.commit()?;
        Ok(count)
    }

    pub fn history(&self, limit: u32) -> Result<Vec<HistoryRow>> {
        let mut statement = self.connection.prepare("SELECT session_id, agent, provider, model, project, started_at, input_tokens, output_tokens, cached_input_tokens, cost_usd, cost_microusd, priced, pricing_source, utilization_percent, measurement, source FROM sessions ORDER BY started_at DESC LIMIT ?1")?;
        let rows = statement
            .query_map([limit], |row| Ok(row_from_sql(row)))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn status(&self) -> Result<DatabaseStatus> {
        let schema_version = self
            .connection
            .query_row(
                "SELECT value FROM schema_meta WHERE key = 'schema_version'",
                [],
                |row| row.get::<_, String>(0),
            )?
            .parse()
            .unwrap_or(0);
        let sessions = self
            .connection
            .query_row("SELECT COUNT(*) FROM sessions", [], |row| {
                row.get::<_, i64>(0)
            })? as u64;
        let tracked_files =
            self.connection
                .query_row("SELECT COUNT(*) FROM ingest_files", [], |row| {
                    row.get::<_, i64>(0)
                })? as u64;
        Ok(DatabaseStatus {
            schema_version,
            sessions,
            tracked_files,
        })
    }

    pub fn verify(&self) -> Result<()> {
        let integrity: String = self
            .connection
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
        if integrity != "ok" {
            anyhow::bail!("SQLite integrity check failed: {integrity}")
        }
        let foreign_keys: i64 = self.connection.query_row(
            "SELECT COUNT(*) FROM pragma_foreign_key_check",
            [],
            |row| row.get(0),
        )?;
        if foreign_keys != 0 {
            anyhow::bail!("SQLite foreign-key check found {foreign_keys} violation(s)")
        }
        Ok(())
    }

    pub fn backup(&self, destination: &Path) -> Result<()> {
        if destination.exists() {
            anyhow::bail!(
                "refusing to overwrite existing backup {}",
                destination.display()
            )
        }
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }
        self.connection
            .execute("VACUUM INTO ?1", [destination.display().to_string()])?;
        Ok(())
    }

    pub fn aggregates(&self, dimension: &str) -> Result<Vec<AggregateRow>> {
        let column = match dimension {
            "project" => "COALESCE(project, '(unknown project)')",
            "provider" => "provider",
            "model" => "model",
            "agent" => "agent",
            "day" => "substr(started_at, 1, 10)",
            _ => anyhow::bail!("unsupported stats dimension `{dimension}`"),
        };
        let query = format!("SELECT {column}, COUNT(*), COALESCE(SUM(input_tokens),0), COALESCE(SUM(output_tokens),0), COALESCE(SUM(cost_microusd),0) / 1000000.0 FROM sessions GROUP BY {column} ORDER BY SUM(cost_microusd) DESC, {column} ASC");
        let mut statement = self.connection.prepare(&query)?;
        let rows = statement
            .query_map([], |row| {
                Ok(AggregateRow {
                    key: row.get(0)?,
                    sessions: row.get::<_, i64>(1)? as u64,
                    input_tokens: row.get::<_, i64>(2)? as u64,
                    output_tokens: row.get::<_, i64>(3)? as u64,
                    cost_usd: row.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn file_changed(&self, path: &Path, size: u64, modified_ns: u128) -> Result<bool> {
        let previous: Option<(u64, u128)> = self
            .connection
            .query_row(
                "SELECT size, modified_ns FROM ingest_files WHERE path = ?1",
                [path.display().to_string()],
                |row| Ok((row.get::<_, i64>(0)? as u64, row.get::<_, i64>(1)? as u128)),
            )
            .optional()?;
        Ok(previous != Some((size, modified_ns)))
    }

    pub fn mark_file_ingested(&self, path: &Path, size: u64, modified_ns: u128) -> Result<()> {
        self.connection.execute("INSERT INTO ingest_files(path, size, modified_ns) VALUES (?1, ?2, ?3) ON CONFLICT(path) DO UPDATE SET size=excluded.size, modified_ns=excluded.modified_ns", params![path.display().to_string(), size as i64, modified_ns as i64])?;
        Ok(())
    }

    pub fn offset(&self, path: &Path) -> Result<IngestOffset> {
        let value = self
            .connection
            .query_row(
                "SELECT byte_offset, pending, fingerprint FROM ingest_offsets WHERE path = ?1",
                [path.display().to_string()],
                |row| {
                    Ok(IngestOffset {
                        byte_offset: row.get::<_, i64>(0)? as u64,
                        pending: row.get(1)?,
                        fingerprint: row.get(2)?,
                    })
                },
            )
            .optional()?;
        Ok(value.unwrap_or(IngestOffset {
            byte_offset: 0,
            pending: String::new(),
            fingerprint: String::new(),
        }))
    }

    pub fn save_offset(
        &self,
        path: &Path,
        offset: u64,
        pending: &str,
        fingerprint: &str,
    ) -> Result<()> {
        self.connection.execute("INSERT INTO ingest_offsets(path, byte_offset, pending, fingerprint) VALUES (?1, ?2, ?3, ?4) ON CONFLICT(path) DO UPDATE SET byte_offset=excluded.byte_offset, pending=excluded.pending, fingerprint=excluded.fingerprint", params![path.display().to_string(), offset as i64, pending, fingerprint])?;
        Ok(())
    }
}

fn insert_session(connection: &rusqlite::Transaction<'_>, item: &SessionReport) -> Result<()> {
    let session = &item.session;
    let key = format!("{}\u{1f}{}", session.source, session.id);
    let measurement = match session.usage.measurement {
        Measurement::Exact => "exact",
        Measurement::Estimated => "estimated",
        Measurement::Unknown => "unknown",
    };
    connection.execute("INSERT INTO sessions(session_key, session_id, agent, provider, model, project, started_at, input_tokens, output_tokens, cached_input_tokens, cost_usd, cost_microusd, priced, pricing_source, utilization_percent, measurement, source, observed_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,datetime('now')) ON CONFLICT(session_key) DO UPDATE SET input_tokens=excluded.input_tokens, output_tokens=excluded.output_tokens, cached_input_tokens=excluded.cached_input_tokens, cost_usd=excluded.cost_usd, cost_microusd=excluded.cost_microusd, priced=excluded.priced, pricing_source=excluded.pricing_source, utilization_percent=excluded.utilization_percent, measurement=excluded.measurement, observed_at=excluded.observed_at", params![key, session.id, session.agent, session.provider, session.model, session.project, session.started_at, session.usage.input_tokens as i64, session.usage.output_tokens as i64, session.usage.cached_input_tokens as i64, item.cost.total_usd, item.cost.cost_microusd, item.cost.priced as i64, item.cost.pricing_source, item.utilization_percent, measurement, session.source])?;
    Ok(())
}

fn row_from_sql(row: &rusqlite::Row<'_>) -> HistoryRow {
    HistoryRow {
        session_id: row.get(0).unwrap_or_default(),
        agent: row.get(1).unwrap_or_default(),
        provider: row.get(2).unwrap_or_default(),
        model: row.get(3).unwrap_or_default(),
        project: row.get(4).unwrap_or_default(),
        started_at: row.get(5).unwrap_or_default(),
        input_tokens: row.get::<_, i64>(6).unwrap_or_default() as u64,
        output_tokens: row.get::<_, i64>(7).unwrap_or_default() as u64,
        cached_input_tokens: row.get::<_, i64>(8).unwrap_or_default() as u64,
        cost_usd: row.get(9).unwrap_or_default(),
        cost_microusd: row.get(10).unwrap_or_default(),
        priced: row.get::<_, i64>(11).unwrap_or_default() != 0,
        pricing_source: row.get(12).unwrap_or_default(),
        utilization_percent: row.get(13).unwrap_or_default(),
        measurement: row.get(14).unwrap_or_default(),
        source: row.get(15).unwrap_or_default(),
    }
}

fn migrate_columns(connection: &mut Connection) -> Result<()> {
    let tx = connection.transaction()?;
    let columns = {
        let mut statement = tx.prepare("PRAGMA table_info(sessions)")?;
        let columns = statement
            .query_map([], |row| row.get::<_, String>(1))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        columns
    };
    if !columns.iter().any(|column| column == "cost_microusd") {
        tx.execute(
            "ALTER TABLE sessions ADD COLUMN cost_microusd INTEGER NOT NULL DEFAULT 0",
            [],
        )?;
        tx.execute("UPDATE sessions SET cost_microusd = CAST(ROUND(cost_usd * 1000000.0) AS INTEGER) WHERE cost_microusd = 0 AND cost_usd != 0", [])?;
    }
    if !columns.iter().any(|column| column == "pricing_source") {
        tx.execute("ALTER TABLE sessions ADD COLUMN pricing_source TEXT", [])?;
    }
    let offset_columns = {
        let mut statement = tx.prepare("PRAGMA table_info(ingest_offsets)")?;
        let columns = statement
            .query_map([], |row| row.get::<_, String>(1))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        columns
    };
    if !offset_columns.iter().any(|column| column == "fingerprint") {
        tx.execute(
            "ALTER TABLE ingest_offsets ADD COLUMN fingerprint TEXT NOT NULL DEFAULT ''",
            [],
        )?;
    }
    tx.execute("UPDATE schema_meta SET value = '3' WHERE key = 'schema_version' AND CAST(value AS INTEGER) < 3", [])?;
    tx.commit()?;
    Ok(())
}

trait OptionalRow<T> {
    fn optional(self) -> rusqlite::Result<Option<T>>;
}
impl<T> OptionalRow<T> for rusqlite::Result<T> {
    fn optional(self) -> rusqlite::Result<Option<T>> {
        match self {
            Ok(value) => Ok(Some(value)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(error) => Err(error),
        }
    }
}
