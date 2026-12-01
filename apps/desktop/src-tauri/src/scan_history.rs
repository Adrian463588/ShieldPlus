use std::{
    error::Error,
    fmt,
    path::Path,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use shieldplus_contracts::scan::{
    SCAN_HISTORY_MAX_PAGE, SCAN_HISTORY_PAGE_SIZE, ScanEngine, ScanHistoryEntry, ScanHistoryPage,
    ScanJobStatus, ScanReport, ScanVerdict,
};

const SCHEMA_VERSION: i64 = 1;
const REPORT_FORMAT_VERSION: i64 = 1;
const MAX_REPORT_BYTES: usize = 8 * 1024 * 1024;

pub struct ScanHistoryStore {
    connection: Mutex<Connection>,
}

#[derive(Debug)]
pub enum ScanHistoryError {
    Sql(rusqlite::Error),
    Json(serde_json::Error),
    UnsupportedSchema(i64),
    NonTerminalReport,
    InconsistentReport,
    ReportTooLarge,
    Poisoned,
    Clock,
    IntegerRange,
    PageOutOfRange,
    ReportIdTooLong,
    InvalidStatus(String),
    InvalidStoredInteger,
}

impl fmt::Display for ScanHistoryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sql(error) => write!(formatter, "SQLite operation failed: {error}"),
            Self::Json(error) => write!(formatter, "Scan report encoding failed: {error}"),
            Self::UnsupportedSchema(version) => {
                write!(
                    formatter,
                    "Database schema version {version} is not supported."
                )
            }
            Self::NonTerminalReport => {
                formatter.write_str("A running scan cannot be persisted as a result.")
            }
            Self::InconsistentReport => {
                formatter.write_str("Scan findings do not match the report verdict.")
            }
            Self::ReportTooLarge => {
                formatter.write_str("The scan report exceeds the local storage limit.")
            }
            Self::Poisoned => formatter.write_str("Scan history storage is unavailable."),
            Self::Clock => formatter.write_str("The system clock is unavailable."),
            Self::IntegerRange => {
                formatter.write_str("A scan value exceeds SQLite's integer range.")
            }
            Self::PageOutOfRange => formatter.write_str("The scan history page is out of range."),
            Self::ReportIdTooLong => formatter.write_str("The scan report ID is too long."),
            Self::InvalidStatus(status) => {
                write!(formatter, "Unknown stored scan status: {status}")
            }
            Self::InvalidStoredInteger => {
                formatter.write_str("A stored scan value is negative or invalid.")
            }
        }
    }
}

impl Error for ScanHistoryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Sql(error) => Some(error),
            Self::Json(error) => Some(error),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for ScanHistoryError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

impl From<serde_json::Error> for ScanHistoryError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

impl ScanHistoryStore {
    /// Opens or creates the local scan database and applies pending migrations.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, ScanHistoryError> {
        Self::initialize(Connection::open(path)?)
    }

    fn initialize(mut connection: Connection) -> Result<Self, ScanHistoryError> {
        connection.busy_timeout(std::time::Duration::from_secs(5))?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        let schema_version: i64 =
            connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if schema_version > SCHEMA_VERSION {
            return Err(ScanHistoryError::UnsupportedSchema(schema_version));
        }
        if schema_version == 0 {
            let transaction =
                connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let locked_schema_version: i64 =
                transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
            if locked_schema_version == 0 {
                transaction.execute_batch(
                    "CREATE TABLE scan_job (
                    id TEXT PRIMARY KEY NOT NULL,
                    mode TEXT NOT NULL,
                    scope_json TEXT NOT NULL,
                    status TEXT NOT NULL CHECK(status IN ('completed', 'partial', 'cancelled', 'failed')),
                    created_at INTEGER NOT NULL,
                    started_at INTEGER NOT NULL,
                    ended_at INTEGER NOT NULL,
                    generation TEXT,
                    scanned INTEGER NOT NULL CHECK(scanned >= 0),
                    skipped INTEGER NOT NULL CHECK(skipped >= 0),
                    detected INTEGER NOT NULL CHECK(detected >= 0),
                    errors INTEGER NOT NULL CHECK(errors >= 0),
                    report_format_version INTEGER NOT NULL,
                    report_json TEXT NOT NULL CHECK(length(report_json) <= 8388608)
                );
                CREATE INDEX idx_scan_job_ended_at ON scan_job(ended_at DESC);
                CREATE TABLE scan_result (
                    id INTEGER PRIMARY KEY,
                    job_id TEXT NOT NULL REFERENCES scan_job(id) ON DELETE CASCADE,
                    file_identity TEXT,
                    path TEXT,
                    sha256 TEXT,
                    verdict TEXT NOT NULL,
                    reason TEXT,
                    coverage_json TEXT NOT NULL,
                    timestamp INTEGER NOT NULL
                );
                CREATE INDEX idx_scan_result_job ON scan_result(job_id);
                CREATE TABLE detection (
                    id INTEGER PRIMARY KEY,
                    result_id INTEGER NOT NULL REFERENCES scan_result(id) ON DELETE CASCADE,
                    engine TEXT NOT NULL,
                    rule_id TEXT NOT NULL,
                    severity TEXT,
                    confidence REAL,
                    action_state TEXT NOT NULL
                );
                    PRAGMA user_version = 1;",
                )?;
            } else if locked_schema_version > SCHEMA_VERSION {
                return Err(ScanHistoryError::UnsupportedSchema(locked_schema_version));
            }
            transaction.commit()?;
        }

        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    /// Stores a terminal scan report and its actual findings in one transaction.
    pub fn save(
        &self,
        report: &ScanReport,
        started_at_unix_seconds: u64,
    ) -> Result<(), ScanHistoryError> {
        if report.status == ScanJobStatus::Running {
            return Err(ScanHistoryError::NonTerminalReport);
        }
        if !report.findings.is_empty() && report.verdict != ScanVerdict::Detected {
            return Err(ScanHistoryError::InconsistentReport);
        }

        let report_json = serde_json::to_string(report)?;
        if report_json.len() > MAX_REPORT_BYTES {
            return Err(ScanHistoryError::ReportTooLarge);
        }
        let scope_json = serde_json::to_string(&report.targets)?;
        let coverage_json = serde_json::json!({
            "clamav": report.clamav,
            "yaraX": report.yara_x,
        })
        .to_string();
        let started_at = sqlite_integer(started_at_unix_seconds)?;
        let ended_at = sqlite_integer(now_unix_seconds()?)?;
        let scanned = sqlite_integer(report.scanned_files)?;
        let skipped = sqlite_integer(report.skipped_files)?;
        let detected = sqlite_integer(report.detected_files)?;
        let errors = sqlite_integer(report.error_files)?;
        let generation = match (report.engine_version.as_deref(), report.signature_version) {
            (Some(engine), Some(signature)) => Some(format!("{engine}:{signature}")),
            _ => None,
        };

        let mut connection = self
            .connection
            .lock()
            .map_err(|_| ScanHistoryError::Poisoned)?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        transaction.execute(
            "INSERT INTO scan_job (
                id, mode, scope_json, status, created_at, started_at, ended_at, generation,
                scanned, skipped, detected, errors, report_format_version, report_json
            ) VALUES (?1, 'quick', ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                report.job_id,
                scope_json,
                status_name(report.status),
                started_at,
                started_at,
                ended_at,
                generation,
                scanned,
                skipped,
                detected,
                errors,
                REPORT_FORMAT_VERSION,
                report_json,
            ],
        )?;

        for finding in &report.findings {
            transaction.execute(
                "INSERT INTO scan_result (
                    job_id, file_identity, path, sha256, verdict, reason, coverage_json, timestamp
                ) VALUES (?1, NULL, ?2, NULL, 'detected', NULL, ?3, ?4)",
                params![report.job_id, finding.path, coverage_json, ended_at],
            )?;
            let result_id = transaction.last_insert_rowid();
            transaction.execute(
                "INSERT INTO detection (result_id, engine, rule_id, severity, confidence, action_state)
                 VALUES (?1, ?2, ?3, NULL, NULL, 'notRemediated')",
                params![result_id, engine_name(finding.engine), finding.signature],
            )?;
        }

        for issue in &report.issues {
            transaction.execute(
                "INSERT INTO scan_result (
                    job_id, file_identity, path, sha256, verdict, reason, coverage_json, timestamp
                ) VALUES (?1, NULL, ?2, NULL, 'unknown', ?3, ?4, ?5)",
                params![
                    report.job_id,
                    issue.path,
                    issue.reason,
                    coverage_json,
                    ended_at
                ],
            )?;
        }

        transaction.commit()?;
        Ok(())
    }

    /// Loads the most recently completed scan report, or `None` when no scan exists.
    pub fn latest(&self) -> Result<Option<ScanReport>, ScanHistoryError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| ScanHistoryError::Poisoned)?;
        let report_length =
            i64::try_from(MAX_REPORT_BYTES + 1).map_err(|_| ScanHistoryError::IntegerRange)?;
        let row = connection
            .query_row(
                "SELECT substr(report_json, 1, ?1), length(report_json)
                 FROM scan_job ORDER BY ended_at DESC, rowid DESC LIMIT 1",
                params![report_length],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
            )
            .optional()?;
        decode_report(row, report_length)
    }

    /// Loads one bounded page of saved scan metadata, newest first.
    pub fn list_page(&self, page: u32) -> Result<ScanHistoryPage, ScanHistoryError> {
        if page > SCAN_HISTORY_MAX_PAGE {
            return Err(ScanHistoryError::PageOutOfRange);
        }
        let offset = i64::from(page)
            .checked_mul(i64::from(SCAN_HISTORY_PAGE_SIZE))
            .ok_or(ScanHistoryError::IntegerRange)?;
        let connection = self
            .connection
            .lock()
            .map_err(|_| ScanHistoryError::Poisoned)?;
        let mut statement = connection.prepare_cached(
            "SELECT id, mode, status, ended_at, scanned, skipped, detected, errors
             FROM scan_job ORDER BY ended_at DESC, rowid DESC LIMIT ?1 OFFSET ?2",
        )?;
        let mut rows = statement.query(params![i64::from(SCAN_HISTORY_PAGE_SIZE + 1), offset])?;
        let mut entries = Vec::with_capacity(SCAN_HISTORY_PAGE_SIZE as usize);
        let mut has_more = false;
        while let Some(row) = rows.next()? {
            if entries.len() == SCAN_HISTORY_PAGE_SIZE as usize {
                has_more = true;
                break;
            }
            let status = row.get::<_, String>(2)?;
            entries.push(ScanHistoryEntry {
                job_id: row.get(0)?,
                mode: row.get(1)?,
                status: parse_status(&status)?,
                ended_at_unix_seconds: unsigned_sqlite_integer(row.get(3)?)?,
                scanned_files: unsigned_sqlite_integer(row.get(4)?)?,
                skipped_files: unsigned_sqlite_integer(row.get(5)?)?,
                detected_files: unsigned_sqlite_integer(row.get(6)?)?,
                error_files: unsigned_sqlite_integer(row.get(7)?)?,
            });
        }
        Ok(ScanHistoryPage {
            entries,
            page,
            has_more,
        })
    }

    /// Loads the full persisted report for an ID returned by `list_page`.
    pub fn by_id(&self, job_id: &str) -> Result<Option<ScanReport>, ScanHistoryError> {
        if job_id.len() > 64 {
            return Err(ScanHistoryError::ReportIdTooLong);
        }
        let connection = self
            .connection
            .lock()
            .map_err(|_| ScanHistoryError::Poisoned)?;
        let report_length =
            i64::try_from(MAX_REPORT_BYTES + 1).map_err(|_| ScanHistoryError::IntegerRange)?;
        let row = connection
            .query_row(
                "SELECT substr(report_json, 1, ?2), length(report_json)
                 FROM scan_job WHERE id = ?1",
                params![job_id, report_length],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
            )
            .optional()?;
        decode_report(row, report_length)
    }

    #[cfg(test)]
    fn open_in_memory() -> Result<Self, ScanHistoryError> {
        Self::initialize(Connection::open_in_memory()?)
    }

    #[cfg(test)]
    fn table_count(&self, table: &str) -> Result<i64, ScanHistoryError> {
        let connection = self
            .connection
            .lock()
            .map_err(|_| ScanHistoryError::Poisoned)?;
        let query = format!("SELECT count(*) FROM {table}");
        Ok(connection.query_row(&query, [], |row| row.get(0))?)
    }
}

fn decode_report(
    row: Option<(String, i64)>,
    max_length: i64,
) -> Result<Option<ScanReport>, ScanHistoryError> {
    match row {
        Some((_, length)) if length >= max_length => Err(ScanHistoryError::ReportTooLarge),
        Some((json, _)) => serde_json::from_str(&json).map(Some).map_err(Into::into),
        None => Ok(None),
    }
}

fn parse_status(status: &str) -> Result<ScanJobStatus, ScanHistoryError> {
    match status {
        "running" => Ok(ScanJobStatus::Running),
        "completed" => Ok(ScanJobStatus::Completed),
        "partial" => Ok(ScanJobStatus::Partial),
        "cancelled" => Ok(ScanJobStatus::Cancelled),
        "failed" => Ok(ScanJobStatus::Failed),
        _ => Err(ScanHistoryError::InvalidStatus(status.to_owned())),
    }
}

fn now_unix_seconds() -> Result<u64, ScanHistoryError> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| ScanHistoryError::Clock)?
        .as_secs())
}

fn sqlite_integer(value: u64) -> Result<i64, ScanHistoryError> {
    i64::try_from(value).map_err(|_| ScanHistoryError::IntegerRange)
}

fn unsigned_sqlite_integer(value: i64) -> Result<u64, ScanHistoryError> {
    u64::try_from(value).map_err(|_| ScanHistoryError::InvalidStoredInteger)
}

fn status_name(status: ScanJobStatus) -> &'static str {
    match status {
        ScanJobStatus::Running => "running",
        ScanJobStatus::Completed => "completed",
        ScanJobStatus::Partial => "partial",
        ScanJobStatus::Cancelled => "cancelled",
        ScanJobStatus::Failed => "failed",
    }
}

fn engine_name(engine: ScanEngine) -> &'static str {
    match engine {
        ScanEngine::ClamAv => "clamAv",
        ScanEngine::YaraX => "yaraX",
    }
}

#[cfg(test)]
mod tests {
    use std::{
        path::PathBuf,
        sync::{Arc, Barrier},
        thread,
    };

    use shieldplus_contracts::scan::{
        EngineOutcome, ScanEngine, ScanFinding, ScanJobStatus, ScanReport, ScanVerdict,
    };

    use super::{MAX_REPORT_BYTES, ScanHistoryError, ScanHistoryStore};

    #[test]
    fn scan_report_round_trips_through_the_store() {
        let store = ScanHistoryStore::open_in_memory().expect("store should initialize");
        let report = sample_report("quick-test-1");

        store
            .save(&report, 1_764_000_000)
            .expect("report should be stored");
        let findings_json = serde_json::to_value(report.findings[0].engine)
            .expect("engine identifier should serialize");
        assert_eq!(findings_json, "clamAv");

        assert_eq!(
            store.latest().expect("stored report should load"),
            Some(report)
        );
        let connection = store
            .connection
            .lock()
            .expect("connection lock should be available");
        let foreign_keys: i64 = connection
            .pragma_query_value(None, "foreign_keys", |row| row.get(0))
            .expect("foreign key enforcement should be readable");
        let schema_version: i64 = connection
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .expect("schema version should be readable");
        assert_eq!(foreign_keys, 1);
        assert_eq!(schema_version, 1);
        drop(connection);
        assert_eq!(store.table_count("scan_job").unwrap(), 1);
        assert_eq!(store.table_count("scan_result").unwrap(), 1);
        assert_eq!(store.table_count("detection").unwrap(), 1);
    }

    #[test]
    fn file_database_preserves_reports_after_reopen() {
        let directory = tempfile::tempdir().expect("temporary directory should be created");
        let path: PathBuf = directory.path().join("scan-history.sqlite3");
        let first = sample_report("quick-persistent-1");
        let latest = sample_report("quick-persistent-2");

        let store = ScanHistoryStore::open(&path).expect("database should open");
        store
            .save(&first, 1_764_000_000)
            .expect("first report should be stored");
        store
            .save(&latest, 1_764_000_001)
            .expect("latest report should be stored");
        drop(store);

        let reopened = ScanHistoryStore::open(&path).expect("database should reopen");
        assert_eq!(
            reopened.latest().expect("latest report should load"),
            Some(latest)
        );
        assert_eq!(reopened.table_count("scan_job").unwrap(), 2);
    }

    #[test]
    fn history_pages_are_bounded_and_newest_first() {
        let store = ScanHistoryStore::open_in_memory().expect("store should initialize");
        for index in 0..27 {
            store
                .save(&sample_report(&format!("quick-{index:02}")), 1_764_000_000)
                .expect("report should be stored");
        }

        let first = store.list_page(0).expect("first history page should load");
        assert_eq!(first.entries.len(), 25);
        assert_eq!(first.entries[0].job_id, "quick-26");
        assert_eq!(first.entries[24].job_id, "quick-02");
        assert!(first.has_more);

        let second = store.list_page(1).expect("second history page should load");
        assert_eq!(second.entries.len(), 2);
        assert_eq!(second.entries[0].job_id, "quick-01");
        assert_eq!(second.entries[1].job_id, "quick-00");
        assert!(!second.has_more);
    }

    #[test]
    fn history_page_index_is_bounded() {
        let store = ScanHistoryStore::open_in_memory().expect("store should initialize");
        assert!(matches!(
            store.list_page(10_001),
            Err(ScanHistoryError::PageOutOfRange)
        ));
    }

    #[test]
    fn persisted_report_can_be_loaded_by_id() {
        let store = ScanHistoryStore::open_in_memory().expect("store should initialize");
        let report = sample_report("quick-by-id");
        store
            .save(&report, 1_764_000_000)
            .expect("report should be stored");

        assert_eq!(store.by_id("quick-by-id").unwrap(), Some(report));
        assert_eq!(store.by_id("missing-id").unwrap(), None);
        assert!(matches!(
            store.by_id(&"x".repeat(65)),
            Err(ScanHistoryError::ReportIdTooLong)
        ));
    }

    #[test]
    fn concurrent_first_open_applies_the_migration_once() {
        let directory = tempfile::tempdir().expect("temporary directory should be created");
        let path = directory.path().join("concurrent-scan-history.sqlite3");
        let barrier = Arc::new(Barrier::new(8));
        let workers = (0..8)
            .map(|_| {
                let path = path.clone();
                let barrier = Arc::clone(&barrier);
                thread::spawn(move || {
                    barrier.wait();
                    ScanHistoryStore::open(path)
                })
            })
            .collect::<Vec<_>>();

        for worker in workers {
            let store = worker
                .join()
                .expect("database opener should not panic")
                .expect("concurrent database opening should succeed");
            assert_eq!(store.table_count("scan_job").unwrap(), 0);
        }
    }

    #[test]
    fn failed_detection_insert_rolls_back_the_job_and_result_rows() {
        let store = ScanHistoryStore::open_in_memory().expect("store should initialize");
        {
            let connection = store
                .connection
                .lock()
                .expect("connection lock should be available");
            connection
                .execute_batch(
                    "CREATE TRIGGER reject_test_detection BEFORE INSERT ON detection
                     WHEN NEW.rule_id = 'Fixture.Rule'
                     BEGIN SELECT RAISE(ABORT, 'fixture failure'); END;",
                )
                .expect("test trigger should be created");
        }

        assert!(matches!(
            store.save(&sample_report("quick-rollback-1"), 1_764_000_000),
            Err(ScanHistoryError::Sql(_))
        ));
        assert_eq!(store.table_count("scan_job").unwrap(), 0);
        assert_eq!(store.table_count("scan_result").unwrap(), 0);
        assert_eq!(store.table_count("detection").unwrap(), 0);
    }

    #[test]
    fn oversized_report_is_rejected_without_persisting_a_partial_job() {
        let store = ScanHistoryStore::open_in_memory().expect("store should initialize");
        let mut report = sample_report("quick-oversized-1");
        report.targets = vec!["x".repeat(MAX_REPORT_BYTES + 1)];

        assert!(store.save(&report, 1_764_000_000).is_err());
        assert_eq!(store.table_count("scan_job").unwrap(), 0);
    }

    fn sample_report(job_id: &str) -> ScanReport {
        ScanReport {
            job_id: job_id.to_owned(),
            status: ScanJobStatus::Partial,
            verdict: ScanVerdict::Detected,
            clamav: EngineOutcome::Detected,
            yara_x: EngineOutcome::Unavailable,
            engine_version: Some("1.5.3".to_owned()),
            signature_version: Some(28_096),
            signature_built_at_unix_seconds: Some(1_764_000_000),
            targets: vec!["C:\\fixture".to_owned()],
            scanned_files: 4,
            skipped_files: 0,
            detected_files: 1,
            error_files: 0,
            findings: vec![ScanFinding {
                engine: ScanEngine::ClamAv,
                path: "C:\\fixture\\sample.txt".to_owned(),
                signature: "Fixture.Rule".to_owned(),
            }],
            issues: Vec::new(),
        }
    }
}
