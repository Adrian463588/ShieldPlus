mod schema;

use std::{
    collections::HashMap,
    error::Error,
    fmt,
    path::Path,
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use shieldplus_contracts::{
    ipc::{ActivityEvent, ActivityEventsPage, AppSettings, NotificationItem, SettingsPatch},
    network::{
        DnsAction, DnsRuleEntry, FirewallAction, FirewallDirection, FirewallProfile,
        FirewallRuleEntry,
    },
    privacy::ParentalFilterPolicy,
    protection::{
        AlertSeverity, BehavioralAlert, BehavioralAlertStatus, BehavioralCategory, MissedRunPolicy,
        ScanSchedule, ScheduleCadence,
    },
    scan::{
        ChannelCheckState, ExclusionEntry, ExclusionKind, QuarantineItem, QuarantineState,
        SCAN_HISTORY_MAX_PAGE, SCAN_HISTORY_PAGE_SIZE, ScanEngine, ScanHistoryEntry,
        ScanHistoryPage, ScanJobStatus, ScanMode, ScanReport, ScanVerdict, UpdateChannel,
        UpdateChannelStatus, UpdateGeneration, UpdateJobSummary,
    },
    security_intel::{
        CanaryState, CanaryStatus, CorrelatedThreatRecord, IntegrityBaselineEntry,
        IntegrityBaselineStatus, SignatureTrustStatus,
    },
};
use uuid::Uuid;

use crate::schema::{CURRENT_SCHEMA_VERSION, apply_migrations};

const REPORT_FORMAT_VERSION: i64 = 1;
const MAX_REPORT_BYTES: usize = 8 * 1024 * 1024;
const EVENT_PAGE_SIZE: u32 = 25;

pub struct Storage {
    connection: Mutex<Connection>,
}

#[derive(Debug)]
pub enum StorageError {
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
    RevisionConflict,
    NotFound,
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sql(error) => write!(formatter, "SQLite operation failed: {error}"),
            Self::Json(error) => write!(formatter, "Storage JSON encoding failed: {error}"),
            Self::UnsupportedSchema(version) => {
                write!(
                    formatter,
                    "Database schema version {version} is not supported."
                )
            }
            Self::NonTerminalReport => {
                formatter.write_str("A running scan cannot be persisted as a terminal report.")
            }
            Self::InconsistentReport => {
                formatter.write_str("Scan findings do not match the report verdict.")
            }
            Self::ReportTooLarge => {
                formatter.write_str("The scan report exceeds the local storage limit.")
            }
            Self::Poisoned => formatter.write_str("Local storage lock is unavailable."),
            Self::Clock => formatter.write_str("The system clock is unavailable."),
            Self::IntegerRange => formatter.write_str("A value exceeds SQLite integer range."),
            Self::PageOutOfRange => formatter.write_str("The requested page is out of range."),
            Self::ReportIdTooLong => formatter.write_str("The report ID exceeds 64 bytes."),
            Self::InvalidStatus(status) => write!(formatter, "Unknown stored status: {status}"),
            Self::InvalidStoredInteger => formatter.write_str("Stored integer is out of range."),
            Self::RevisionConflict => {
                formatter.write_str("A newer policy revision is active. Refresh and retry.")
            }
            Self::NotFound => formatter.write_str("The requested record was not found."),
        }
    }
}

impl Error for StorageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Sql(error) => Some(error),
            Self::Json(error) => Some(error),
            _ => None,
        }
    }
}

impl From<rusqlite::Error> for StorageError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

impl From<serde_json::Error> for StorageError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmartCacheRecord {
    pub file_identity: String,
    pub volume_serial: u32,
    pub file_index: u64,
    pub size_bytes: u64,
    pub modified_unix_seconds: u64,
    pub sha256: String,
    pub generation_key: String,
    pub verdict: ScanVerdict,
}

impl Storage {
    /// Opens or creates the local SQLite database and runs pending migrations transactionally.
    ///
    /// # Errors
    /// Returns `StorageError` when opening SQLite fails or schema version is newer than supported.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        Self::initialize(Connection::open(path)?)
    }

    /// Opens an in-memory SQLite store for isolated tests.
    ///
    /// # Errors
    /// Returns `StorageError` when migration fails.
    pub fn open_in_memory() -> Result<Self, StorageError> {
        Self::initialize(Connection::open_in_memory()?)
    }

    fn initialize(mut connection: Connection) -> Result<Self, StorageError> {
        connection.busy_timeout(std::time::Duration::from_secs(5))?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        let schema_version: i64 =
            connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
        if schema_version > CURRENT_SCHEMA_VERSION {
            return Err(StorageError::UnsupportedSchema(schema_version));
        }
        if schema_version < CURRENT_SCHEMA_VERSION {
            let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let locked_version: i64 =
                tx.pragma_query_value(None, "user_version", |row| row.get(0))?;
            if locked_version > CURRENT_SCHEMA_VERSION {
                return Err(StorageError::UnsupportedSchema(locked_version));
            }
            if locked_version < CURRENT_SCHEMA_VERSION {
                apply_migrations(&tx, locked_version)?;
            }
            tx.commit()?;
        }
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    /// Returns the active SQLite `user_version`.
    ///
    /// # Errors
    /// Returns `StorageError` when querying PRAGMA fails.
    pub fn schema_version(&self) -> Result<i64, StorageError> {
        let conn = self.lock_conn()?;
        Ok(conn.pragma_query_value(None, "user_version", |row| row.get(0))?)
    }

    /// Saves a terminal `ScanReport` plus normalized rows in a single atomic transaction.
    ///
    /// # Errors
    /// Returns `StorageError` for non-terminal reports, inconsistent verdicts, or SQL errors.
    pub fn save_scan_report(
        &self,
        report: &ScanReport,
        started_at_unix_seconds: u64,
    ) -> Result<(), StorageError> {
        if matches!(
            report.status,
            ScanJobStatus::Running | ScanJobStatus::Queued | ScanJobStatus::Paused
        ) {
            return Err(StorageError::NonTerminalReport);
        }
        if !report.findings.is_empty() && report.verdict != ScanVerdict::Detected {
            return Err(StorageError::InconsistentReport);
        }

        let report_json = serde_json::to_string(report)?;
        if report_json.len() > MAX_REPORT_BYTES {
            return Err(StorageError::ReportTooLarge);
        }
        let scope_json = serde_json::to_string(&report.targets)?;
        let coverage_json = serde_json::json!({
            "clamav": report.clamav,
            "yaraX": report.yara_x,
        })
        .to_string();
        let started_at = sqlite_int(started_at_unix_seconds)?;
        let ended_at = sqlite_int(if report.ended_at_unix_seconds > 0 {
            report.ended_at_unix_seconds
        } else {
            now_unix_seconds()?
        })?;
        let scanned = sqlite_int(report.scanned_files)?;
        let skipped = sqlite_int(report.skipped_files)?;
        let detected = sqlite_int(report.detected_files)?;
        let errors = sqlite_int(report.error_files)?;
        let generation = match (
            report.engine_version.as_deref(),
            report.signature_version,
            report.yara_generation.as_deref(),
        ) {
            (Some(engine), Some(sig), Some(yara)) => Some(format!("{engine}:{sig}:yara-{yara}")),
            (Some(engine), Some(sig), None) => Some(format!("{engine}:{sig}")),
            _ => None,
        };

        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO scan_job (
                id, mode, scope_json, status, created_at, started_at, ended_at, generation,
                scanned, skipped, detected, errors, report_format_version, report_json
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            params![
                report.job_id,
                mode_name(report.mode),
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
            tx.execute(
                "INSERT INTO scan_result (
                    job_id, file_identity, path, sha256, verdict, reason, coverage_json, timestamp
                ) VALUES (?1, NULL, ?2, ?3, 'detected', NULL, ?4, ?5)",
                params![
                    report.job_id,
                    finding.path,
                    finding.sha256,
                    coverage_json,
                    ended_at
                ],
            )?;
            let result_id = tx.last_insert_rowid();
            tx.execute(
                "INSERT INTO detection (result_id, engine, rule_id, severity, confidence, action_state)
                 VALUES (?1, ?2, ?3, NULL, NULL, 'notRemediated')",
                params![result_id, engine_name(finding.engine), finding.signature],
            )?;
        }

        for issue in &report.issues {
            tx.execute(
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

        tx.commit()?;
        Ok(())
    }

    /// Loads the latest persisted scan report.
    ///
    /// # Errors
    /// Returns `StorageError` when querying or decoding fails.
    pub fn latest_scan_report(&self) -> Result<Option<ScanReport>, StorageError> {
        let conn = self.lock_conn()?;
        let max_len =
            i64::try_from(MAX_REPORT_BYTES + 1).map_err(|_| StorageError::IntegerRange)?;
        let row = conn
            .query_row(
                "SELECT substr(report_json, 1, ?1), length(report_json)
                 FROM scan_job ORDER BY ended_at DESC, rowid DESC LIMIT 1",
                params![max_len],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
            )
            .optional()?;
        decode_report(row, max_len)
    }

    /// Lists one bounded page of scan history entries newest-first.
    ///
    /// # Errors
    /// Returns `StorageError::PageOutOfRange` above `SCAN_HISTORY_MAX_PAGE`.
    pub fn list_scan_history(&self, page: u32) -> Result<ScanHistoryPage, StorageError> {
        if page > SCAN_HISTORY_MAX_PAGE {
            return Err(StorageError::PageOutOfRange);
        }
        let offset = i64::from(page)
            .checked_mul(i64::from(SCAN_HISTORY_PAGE_SIZE))
            .ok_or(StorageError::IntegerRange)?;
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare_cached(
            "SELECT id, mode, status, ended_at, scanned, skipped, detected, errors
             FROM scan_job ORDER BY ended_at DESC, rowid DESC LIMIT ?1 OFFSET ?2",
        )?;
        let mut rows = stmt.query(params![i64::from(SCAN_HISTORY_PAGE_SIZE + 1), offset])?;
        let mut entries = Vec::with_capacity(SCAN_HISTORY_PAGE_SIZE as usize);
        let mut has_more = false;
        while let Some(row) = rows.next()? {
            if entries.len() == SCAN_HISTORY_PAGE_SIZE as usize {
                has_more = true;
                break;
            }
            let status: String = row.get(2)?;
            entries.push(ScanHistoryEntry {
                job_id: row.get(0)?,
                mode: row.get(1)?,
                status: parse_status(&status)?,
                ended_at_unix_seconds: unsigned_int(row.get(3)?)?,
                scanned_files: unsigned_int(row.get(4)?)?,
                skipped_files: unsigned_int(row.get(5)?)?,
                detected_files: unsigned_int(row.get(6)?)?,
                error_files: unsigned_int(row.get(7)?)?,
            });
        }
        Ok(ScanHistoryPage {
            entries,
            page,
            has_more,
        })
    }

    /// Loads a persisted `ScanReport` by ID.
    ///
    /// # Errors
    /// Returns `StorageError::ReportIdTooLong` when `job_id` exceeds 64 bytes.
    pub fn get_scan_report(&self, job_id: &str) -> Result<Option<ScanReport>, StorageError> {
        if job_id.len() > 64 {
            return Err(StorageError::ReportIdTooLong);
        }
        let conn = self.lock_conn()?;
        let max_len =
            i64::try_from(MAX_REPORT_BYTES + 1).map_err(|_| StorageError::IntegerRange)?;
        let row = conn
            .query_row(
                "SELECT substr(report_json, 1, ?2), length(report_json)
                 FROM scan_job WHERE id = ?1",
                params![job_id, max_len],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
            )
            .optional()?;
        decode_report(row, max_len)
    }

    /// Looks up a Smart Scan cache hit matching file identity, size, modified time, SHA-256, and active generation.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn lookup_smart_cache(
        &self,
        file_identity: &str,
        size_bytes: u64,
        modified_unix_seconds: u64,
        sha256: &str,
        generation_key: &str,
    ) -> Result<Option<ScanVerdict>, StorageError> {
        let conn = self.lock_conn()?;
        let verdict_str: Option<String> = conn
            .query_row(
                "SELECT verdict FROM smart_cache
                 WHERE file_identity = ?1 AND size_bytes = ?2 AND modified_unix_seconds = ?3
                   AND sha256 = ?4 AND generation_key = ?5",
                params![
                    file_identity,
                    sqlite_int(size_bytes)?,
                    sqlite_int(modified_unix_seconds)?,
                    sha256,
                    generation_key,
                ],
                |row| row.get(0),
            )
            .optional()?;
        Ok(verdict_str.and_then(|v| match v.as_str() {
            "clean" => Some(ScanVerdict::Clean),
            "detected" => Some(ScanVerdict::Detected),
            _ => None,
        }))
    }

    /// Inserts or updates one validated Smart Scan cache entry.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn upsert_smart_cache(&self, record: &SmartCacheRecord) -> Result<(), StorageError> {
        let verdict = match record.verdict {
            ScanVerdict::Clean => "clean",
            ScanVerdict::Detected => "detected",
            ScanVerdict::Unknown => return Ok(()),
        };
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO smart_cache (
                file_identity, volume_serial, file_index, size_bytes, modified_unix_seconds,
                sha256, generation_key, verdict, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            ON CONFLICT(file_identity) DO UPDATE SET
                volume_serial = excluded.volume_serial,
                file_index = excluded.file_index,
                size_bytes = excluded.size_bytes,
                modified_unix_seconds = excluded.modified_unix_seconds,
                sha256 = excluded.sha256,
                generation_key = excluded.generation_key,
                verdict = excluded.verdict,
                updated_at = excluded.updated_at",
            params![
                record.file_identity,
                i64::from(record.volume_serial),
                sqlite_int(record.file_index)?,
                sqlite_int(record.size_bytes)?,
                sqlite_int(record.modified_unix_seconds)?,
                record.sha256,
                record.generation_key,
                verdict,
                sqlite_int(now_unix_seconds()?)?,
            ],
        )?;
        Ok(())
    }

    /// Clears Smart Scan cache when rules, engines, or exclusions change.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn invalidate_smart_cache(&self) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM smart_cache", [])?;
        Ok(())
    }

    /// Loads all clean Smart Scan cache records for a generation key in one SQLite query (`E18-F01`).
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure or invalid stored integers.
    pub fn load_clean_smart_cache_map(
        &self,
        generation_key: &str,
    ) -> Result<HashMap<String, SmartCacheRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT file_identity, volume_serial, file_index, size_bytes, modified_unix_seconds, sha256
             FROM smart_cache WHERE generation_key = ?1 AND verdict = 'clean'",
        )?;
        let rows = stmt.query_map(params![generation_key], |row| {
            let file_identity: String = row.get(0)?;
            let vol_raw: i64 = row.get(1)?;
            let idx_raw: i64 = row.get(2)?;
            let size_raw: i64 = row.get(3)?;
            let mod_raw: i64 = row.get(4)?;
            let sha256: String = row.get(5)?;
            Ok((file_identity, vol_raw, idx_raw, size_raw, mod_raw, sha256))
        })?;
        let mut out = HashMap::new();
        for row in rows {
            let (file_identity, vol_raw, idx_raw, size_raw, mod_raw, sha256) = row?;
            let volume_serial = u32::try_from(vol_raw).unwrap_or(0);
            let file_index = u64::try_from(idx_raw).unwrap_or(0);
            let size_bytes = u64::try_from(size_raw).unwrap_or(0);
            let modified_unix_seconds = u64::try_from(mod_raw).unwrap_or(0);
            out.insert(
                file_identity.clone(),
                SmartCacheRecord {
                    file_identity,
                    volume_serial,
                    file_index,
                    size_bytes,
                    modified_unix_seconds,
                    sha256,
                    generation_key: generation_key.to_owned(),
                    verdict: ScanVerdict::Clean,
                },
            );
        }
        Ok(out)
    }

    /// Inserts or updates a batch of validated Smart Scan cache records inside one transaction (`E18-F01`).
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn upsert_smart_cache_batch(
        &self,
        records: &[SmartCacheRecord],
    ) -> Result<(), StorageError> {
        if records.is_empty() {
            return Ok(());
        }
        let now = sqlite_int(now_unix_seconds()?)?;
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        {
            let mut stmt = tx.prepare_cached(
                "INSERT INTO smart_cache (
                    file_identity, volume_serial, file_index, size_bytes, modified_unix_seconds,
                    sha256, generation_key, verdict, updated_at
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                ON CONFLICT(file_identity) DO UPDATE SET
                    volume_serial = excluded.volume_serial,
                    file_index = excluded.file_index,
                    size_bytes = excluded.size_bytes,
                    modified_unix_seconds = excluded.modified_unix_seconds,
                    sha256 = excluded.sha256,
                    generation_key = excluded.generation_key,
                    verdict = excluded.verdict,
                    updated_at = excluded.updated_at",
            )?;
            for record in records {
                let verdict = match record.verdict {
                    ScanVerdict::Clean => "clean",
                    ScanVerdict::Detected => "detected",
                    ScanVerdict::Unknown => continue,
                };
                stmt.execute(params![
                    record.file_identity,
                    i64::from(record.volume_serial),
                    sqlite_int(record.file_index)?,
                    sqlite_int(record.size_bytes)?,
                    sqlite_int(record.modified_unix_seconds)?,
                    record.sha256,
                    record.generation_key,
                    verdict,
                    now,
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Creates a pending quarantine record and action journal atomically BEFORE moving the file.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn begin_quarantine_pending(&self, item: &QuarantineItem) -> Result<String, StorageError> {
        let journal_id = format!("jrnl-{}", Uuid::new_v4());
        let now = sqlite_int(now_unix_seconds()?)?;
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO quarantine (
                id, detection_id, vault_id, original_path, sha256, size, engine, signature, state, created_at, restored_at
            ) VALUES (?1, NULL, ?2, ?3, ?4, ?5, ?6, ?7, 'pending', ?8, NULL)",
            params![
                item.id,
                item.vault_id,
                item.original_path,
                item.sha256,
                sqlite_int(item.size_bytes)?,
                engine_name(item.engine),
                item.signature,
                sqlite_int(item.created_at_unix_seconds)?,
            ],
        )?;
        tx.execute(
            "INSERT INTO action_journal (id, kind, target_id, state, payload_json, correlation_id, created_at, updated_at)
             VALUES (?1, 'quarantine', ?2, 'pending', ?3, ?4, ?5, ?5)",
            params![
                journal_id,
                item.id,
                serde_json::to_string(item)?,
                item.vault_id,
                now,
            ],
        )?;
        tx.commit()?;
        Ok(journal_id)
    }

    /// Marks quarantine isolation and journal committed after the vault move is verified.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn commit_quarantine_isolated(
        &self,
        item_id: &str,
        journal_id: &str,
    ) -> Result<(), StorageError> {
        let now = sqlite_int(now_unix_seconds()?)?;
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "UPDATE quarantine SET state = 'isolated' WHERE id = ?1",
            params![item_id],
        )?;
        tx.execute(
            "UPDATE action_journal SET state = 'committed', updated_at = ?2 WHERE id = ?1",
            params![journal_id, now],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Marks a pending quarantine/journal failed after crash or move failure.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn fail_quarantine_journal(
        &self,
        item_id: &str,
        journal_id: &str,
    ) -> Result<(), StorageError> {
        let now = sqlite_int(now_unix_seconds()?)?;
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "UPDATE quarantine SET state = 'failed' WHERE id = ?1",
            params![item_id],
        )?;
        tx.execute(
            "UPDATE action_journal SET state = 'failed', updated_at = ?2 WHERE id = ?1",
            params![journal_id, now],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Updates quarantine state to `restored` or `deleted`.
    ///
    /// # Errors
    /// Returns `StorageError::NotFound` if the ID does not exist.
    pub fn update_quarantine_state(
        &self,
        item_id: &str,
        state: QuarantineState,
    ) -> Result<(), StorageError> {
        let now = sqlite_int(now_unix_seconds()?)?;
        let state_str = match state {
            QuarantineState::Pending => "pending",
            QuarantineState::Isolated => "isolated",
            QuarantineState::Restored => "restored",
            QuarantineState::Deleted => "deleted",
            QuarantineState::Failed => "failed",
        };
        let restored_at = if state == QuarantineState::Restored {
            Some(now)
        } else {
            None
        };
        let conn = self.lock_conn()?;
        let changed = conn.execute(
            "UPDATE quarantine SET state = ?2, restored_at = COALESCE(?3, restored_at) WHERE id = ?1",
            params![item_id, state_str, restored_at],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound);
        }
        Ok(())
    }

    /// Lists quarantine records newest first.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn list_quarantine(&self) -> Result<Vec<QuarantineItem>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, vault_id, original_path, sha256, size, engine, signature, state, created_at, restored_at
             FROM quarantine ORDER BY created_at DESC LIMIT 200",
        )?;
        let rows = stmt.query_map([], map_quarantine_row)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Fetches one quarantine record by ID.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn get_quarantine_item(&self, id: &str) -> Result<Option<QuarantineItem>, StorageError> {
        let conn = self.lock_conn()?;
        conn.query_row(
            "SELECT id, vault_id, original_path, sha256, size, engine, signature, state, created_at, restored_at
             FROM quarantine WHERE id = ?1",
            params![id],
            map_quarantine_row,
        )
        .optional()
        .map_err(Into::into)
    }

    /// Lists any pending quarantine journals left behind by an unclean process exit.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn pending_quarantine_journals(
        &self,
    ) -> Result<Vec<(String, QuarantineItem)>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, payload_json FROM action_journal WHERE kind = 'quarantine' AND state = 'pending'",
        )?;
        let mut rows = stmt.query([])?;
        let mut pending = Vec::new();
        while let Some(row) = rows.next()? {
            let jid: String = row.get(0)?;
            let payload: String = row.get(1)?;
            if let Ok(item) = serde_json::from_str::<QuarantineItem>(&payload) {
                pending.push((jid, item));
            }
        }
        Ok(pending)
    }

    /// Lists all active exclusions along with the current policy revision.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn list_exclusions(&self) -> Result<Vec<ExclusionEntry>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, kind, value, reason, actor, revision, created_at
             FROM exclusion ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let kind_str: String = row.get(1)?;
            let kind = match kind_str.as_str() {
                "folderTree" => ExclusionKind::FolderTree,
                "sha256" => ExclusionKind::Sha256,
                _ => ExclusionKind::Path,
            };
            Ok(ExclusionEntry {
                id: row.get(0)?,
                kind,
                value: row.get(2)?,
                reason: row.get(3)?,
                actor: row.get(4)?,
                revision: u64::try_from(row.get::<_, i64>(5)?).unwrap_or(1),
                created_at_unix_seconds: u64::try_from(row.get::<_, i64>(6)?).unwrap_or(0),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Adds an exclusion while validating optimistic revision concurrency against `settings('exclusions_rev')`.
    ///
    /// # Errors
    /// Returns `StorageError::RevisionConflict` if `expected_revision` is stale.
    pub fn add_exclusion(
        &self,
        entry: &ExclusionEntry,
        expected_revision: u64,
    ) -> Result<u64, StorageError> {
        let now = sqlite_int(now_unix_seconds()?)?;
        let kind_str = match entry.kind {
            ExclusionKind::Path => "path",
            ExclusionKind::FolderTree => "folderTree",
            ExclusionKind::Sha256 => "sha256",
        };
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let next_rev = bump_policy_revision(&tx, "exclusions_rev", expected_revision, now)?;
        tx.execute(
            "INSERT INTO exclusion (id, kind, value, reason, actor, revision, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                entry.id,
                kind_str,
                entry.value,
                entry.reason,
                entry.actor,
                sqlite_int(next_rev)?,
                sqlite_int(entry.created_at_unix_seconds)?,
            ],
        )?;
        tx.execute("DELETE FROM smart_cache", [])?;
        tx.commit()?;
        Ok(next_rev)
    }

    /// Removes an exclusion while validating optimistic revision concurrency.
    ///
    /// # Errors
    /// Returns `StorageError::RevisionConflict` or `NotFound`.
    pub fn remove_exclusion(&self, id: &str, expected_revision: u64) -> Result<u64, StorageError> {
        let now = sqlite_int(now_unix_seconds()?)?;
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let next_rev = bump_policy_revision(&tx, "exclusions_rev", expected_revision, now)?;
        let deleted = tx.execute("DELETE FROM exclusion WHERE id = ?1", params![id])?;
        if deleted == 0 {
            return Err(StorageError::NotFound);
        }
        tx.execute("DELETE FROM smart_cache", [])?;
        tx.commit()?;
        Ok(next_rev)
    }

    /// Records and activates a new verified generation for a channel, keeping older ones for rollback.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn activate_generation(&self, generation: &UpdateGeneration) -> Result<(), StorageError> {
        let ch = channel_name(generation.channel);
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "UPDATE engine_generation SET active = 0 WHERE channel = ?1",
            params![ch],
        )?;
        tx.execute(
            "INSERT INTO engine_generation (id, channel, version, signature_version, source, manifest_hash, verified_at, active)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1)
             ON CONFLICT(id) DO UPDATE SET active = 1, verified_at = excluded.verified_at",
            params![
                generation.id,
                ch,
                generation.version,
                generation.signature_version.map(i64::from),
                generation.source,
                generation.manifest_hash,
                sqlite_int(generation.verified_at_unix_seconds)?,
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Rolls back to the most recent prior verified generation for `channel`.
    ///
    /// # Errors
    /// Returns `StorageError::NotFound` if no previous generation exists.
    pub fn rollback_generation(
        &self,
        channel: UpdateChannel,
    ) -> Result<UpdateGeneration, StorageError> {
        let ch = channel_name(channel);
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let prev_id: Option<String> = tx
            .query_row(
                "SELECT id FROM engine_generation WHERE channel = ?1 AND active = 0
                 ORDER BY verified_at DESC, rowid DESC LIMIT 1",
                params![ch],
                |row| row.get(0),
            )
            .optional()?;
        let Some(prev_id) = prev_id else {
            return Err(StorageError::NotFound);
        };
        tx.execute(
            "UPDATE engine_generation SET active = 0 WHERE channel = ?1",
            params![ch],
        )?;
        tx.execute(
            "UPDATE engine_generation SET active = 1 WHERE id = ?1",
            params![prev_id],
        )?;
        let restored = tx.query_row(
            "SELECT id, channel, version, signature_version, source, manifest_hash, verified_at, active
             FROM engine_generation WHERE id = ?1",
            params![prev_id],
            map_generation_row,
        )?;
        tx.commit()?;
        Ok(restored)
    }

    /// Lists recorded engine/feed generations.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn list_generations(&self) -> Result<Vec<UpdateGeneration>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, channel, version, signature_version, source, manifest_hash, verified_at, active
             FROM engine_generation ORDER BY verified_at DESC, rowid DESC LIMIT 50",
        )?;
        let rows = stmt.query_map([], map_generation_row)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Records an update job log entry.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn record_update_job(&self, job: &UpdateJobSummary) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO update_job (id, channel, version, state, message, reboot_required, timestamp)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                job.id,
                channel_name(job.channel),
                job.version,
                job.state,
                job.message,
                i64::from(job.reboot_required),
                sqlite_int(job.timestamp_unix_seconds)?,
            ],
        )?;
        Ok(())
    }

    /// Lists recent update job entries.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn list_update_jobs(&self) -> Result<Vec<UpdateJobSummary>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, channel, version, state, message, reboot_required, timestamp
             FROM update_job ORDER BY timestamp DESC, rowid DESC LIMIT 40",
        )?;
        let rows = stmt.query_map([], |row| {
            let ch_str: String = row.get(1)?;
            Ok(UpdateJobSummary {
                id: row.get(0)?,
                channel: parse_channel(&ch_str),
                version: row.get(2)?,
                state: row.get(3)?,
                message: row.get(4)?,
                reboot_required: row.get::<_, i64>(5)? != 0,
                timestamp_unix_seconds: u64::try_from(row.get::<_, i64>(6)?).unwrap_or(0),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Inserts or updates the persistent check/install state for an update channel.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL or integer conversion failure.
    pub fn upsert_channel_state(&self, status: &UpdateChannelStatus) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let checked = status
            .last_checked_unix_seconds
            .map(sqlite_int)
            .transpose()?;
        let installed = status
            .last_installed_unix_seconds
            .map(sqlite_int)
            .transpose()?;
        let avail_size = status.available_size_bytes.map(sqlite_int).transpose()?;
        conn.execute(
            "INSERT INTO update_channel_state (
                channel, display_name, installed_version, latest_version,
                last_checked, last_installed, state, source, verification_status,
                available_size_bytes, release_notes, download_url, expected_sha256,
                error_message, rollback_available
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
            ON CONFLICT(channel) DO UPDATE SET
                display_name = excluded.display_name,
                installed_version = excluded.installed_version,
                latest_version = excluded.latest_version,
                last_checked = excluded.last_checked,
                last_installed = excluded.last_installed,
                state = excluded.state,
                source = excluded.source,
                verification_status = excluded.verification_status,
                available_size_bytes = excluded.available_size_bytes,
                release_notes = excluded.release_notes,
                download_url = excluded.download_url,
                expected_sha256 = excluded.expected_sha256,
                error_message = excluded.error_message,
                rollback_available = excluded.rollback_available",
            params![
                channel_name(status.channel),
                status.display_name,
                status.installed_version,
                status.latest_version,
                checked,
                installed,
                channel_state_name(status.state),
                status.source,
                status.verification_status,
                avail_size,
                status.release_notes,
                status.download_url,
                status.expected_sha256,
                status.error_message,
                i64::from(status.rollback_available),
            ],
        )?;
        Ok(())
    }

    /// Lists persisted update channel states.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn list_channel_states(&self) -> Result<Vec<UpdateChannelStatus>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT channel, display_name, installed_version, latest_version,
                    last_checked, last_installed, state, source, verification_status,
                    available_size_bytes, release_notes, download_url, expected_sha256,
                    error_message, rollback_available
             FROM update_channel_state",
        )?;
        let rows = stmt.query_map([], |row| {
            let ch_str: String = row.get(0)?;
            let state_str: String = row.get(6)?;
            Ok(UpdateChannelStatus {
                channel: parse_channel(&ch_str),
                display_name: row.get(1)?,
                installed_version: row.get(2)?,
                latest_version: row.get(3)?,
                last_checked_unix_seconds: row
                    .get::<_, Option<i64>>(4)?
                    .and_then(|v| u64::try_from(v).ok()),
                last_installed_unix_seconds: row
                    .get::<_, Option<i64>>(5)?
                    .and_then(|v| u64::try_from(v).ok()),
                state: parse_channel_state(&state_str),
                source: row.get(7)?,
                verification_status: row.get(8)?,
                available_size_bytes: row
                    .get::<_, Option<i64>>(9)?
                    .and_then(|v| u64::try_from(v).ok()),
                release_notes: row.get(10)?,
                download_url: row.get(11)?,
                expected_sha256: row.get(12)?,
                error_message: row.get(13)?,
                rollback_available: row.get::<_, i64>(14)? != 0,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Lists configured scan schedules.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn list_schedules(&self) -> Result<Vec<ScanSchedule>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, name, mode, targets_json, cadence, hour_utc, minute_utc, weekday, interval_hours,
                    timezone, missed_run_policy, next_run, last_run, enabled
             FROM schedule ORDER BY next_run ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let mode_str: String = row.get(2)?;
            let targets_json: String = row.get(3)?;
            let cadence_str: String = row.get(4)?;
            let missed_str: String = row.get(10)?;
            Ok(ScanSchedule {
                id: row.get(0)?,
                name: row.get(1)?,
                mode: parse_mode(&mode_str),
                targets: serde_json::from_str(&targets_json).unwrap_or_default(),
                cadence: match cadence_str.as_str() {
                    "weekly" => ScheduleCadence::Weekly,
                    "intervalHours" => ScheduleCadence::IntervalHours,
                    _ => ScheduleCadence::Daily,
                },
                hour_utc: u8::try_from(row.get::<_, i64>(5)?).unwrap_or(0),
                minute_utc: u8::try_from(row.get::<_, i64>(6)?).unwrap_or(0),
                weekday: row
                    .get::<_, Option<i64>>(7)?
                    .and_then(|v| u8::try_from(v).ok()),
                interval_hours: row
                    .get::<_, Option<i64>>(8)?
                    .and_then(|v| u32::try_from(v).ok()),
                timezone: row.get(9)?,
                missed_run_policy: if missed_str == "skipUntilNext" {
                    MissedRunPolicy::SkipUntilNext
                } else {
                    MissedRunPolicy::RunOnceOnResume
                },
                next_run_unix_seconds: u64::try_from(row.get::<_, i64>(11)?).unwrap_or(0),
                last_run_unix_seconds: row
                    .get::<_, Option<i64>>(12)?
                    .and_then(|v| u64::try_from(v).ok()),
                enabled: row.get::<_, i64>(13)? != 0,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Saves or updates a scan schedule.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL or JSON failure.
    pub fn upsert_schedule(&self, sched: &ScanSchedule) -> Result<(), StorageError> {
        let cadence = match sched.cadence {
            ScheduleCadence::Daily => "daily",
            ScheduleCadence::Weekly => "weekly",
            ScheduleCadence::IntervalHours => "intervalHours",
        };
        let missed = match sched.missed_run_policy {
            MissedRunPolicy::RunOnceOnResume => "runOnceOnResume",
            MissedRunPolicy::SkipUntilNext => "skipUntilNext",
        };
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO schedule (
                id, name, mode, targets_json, cadence, hour_utc, minute_utc, weekday, interval_hours,
                timezone, missed_run_policy, next_run, last_run, last_occurrence_key, enabled
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, NULL, ?14)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                mode = excluded.mode,
                targets_json = excluded.targets_json,
                cadence = excluded.cadence,
                hour_utc = excluded.hour_utc,
                minute_utc = excluded.minute_utc,
                weekday = excluded.weekday,
                interval_hours = excluded.interval_hours,
                timezone = excluded.timezone,
                missed_run_policy = excluded.missed_run_policy,
                next_run = excluded.next_run,
                enabled = excluded.enabled",
            params![
                sched.id,
                sched.name,
                mode_name(sched.mode),
                serde_json::to_string(&sched.targets)?,
                cadence,
                i64::from(sched.hour_utc),
                i64::from(sched.minute_utc),
                sched.weekday.map(i64::from),
                sched.interval_hours.map(i64::from),
                sched.timezone,
                missed,
                sqlite_int(sched.next_run_unix_seconds)?,
                sched.last_run_unix_seconds.map(sqlite_int).transpose()?,
                i64::from(sched.enabled),
            ],
        )?;
        Ok(())
    }

    /// Marks an occurrence key idempotently so a reboot/DST adjustment never duplicates a scheduled run.
    /// Returns `true` if this key was newly claimed; `false` if already run.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn claim_schedule_occurrence(
        &self,
        schedule_id: &str,
        occurrence_key: &str,
        next_run_unix_seconds: u64,
        last_run_unix_seconds: u64,
    ) -> Result<bool, StorageError> {
        let conn = self.lock_conn()?;
        let updated = conn.execute(
            "UPDATE schedule SET last_occurrence_key = ?2, next_run = ?3, last_run = ?4
             WHERE id = ?1 AND (last_occurrence_key IS NULL OR last_occurrence_key <> ?2)",
            params![
                schedule_id,
                occurrence_key,
                sqlite_int(next_run_unix_seconds)?,
                sqlite_int(last_run_unix_seconds)?,
            ],
        )?;
        Ok(updated > 0)
    }

    /// Deletes a scan schedule.
    ///
    /// # Errors
    /// Returns `StorageError::NotFound` if absent.
    pub fn delete_schedule(&self, id: &str) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let changed = conn.execute("DELETE FROM schedule WHERE id = ?1", params![id])?;
        if changed == 0 {
            return Err(StorageError::NotFound);
        }
        Ok(())
    }

    /// Saves or updates an owned firewall rule.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn upsert_firewall_rule(&self, rule: &FirewallRuleEntry) -> Result<(), StorageError> {
        let dir = match rule.direction {
            FirewallDirection::Inbound => "inbound",
            FirewallDirection::Outbound => "outbound",
        };
        let act = match rule.action {
            FirewallAction::Allow => "allow",
            FirewallAction::Block => "block",
        };
        let prof = match rule.profile {
            FirewallProfile::Domain => "domain",
            FirewallProfile::Private => "private",
            FirewallProfile::Public => "public",
            FirewallProfile::All => "all",
        };
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO firewall_rule (
                id, name, application_path, direction, action, profile, protocol, port, enabled, revision, owned_by_shieldplus, applied_in_windows
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                application_path = excluded.application_path,
                direction = excluded.direction,
                action = excluded.action,
                profile = excluded.profile,
                protocol = excluded.protocol,
                port = excluded.port,
                enabled = excluded.enabled,
                revision = excluded.revision,
                applied_in_windows = excluded.applied_in_windows",
            params![
                rule.id,
                rule.name,
                rule.application_path,
                dir,
                act,
                prof,
                rule.protocol,
                rule.port,
                i64::from(rule.enabled),
                sqlite_int(rule.revision)?,
                i64::from(rule.owned_by_shieldplus),
                i64::from(rule.applied_in_windows),
            ],
        )?;
        Ok(())
    }

    /// Lists `ShieldPlus` firewall rules persisted in SQLite.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn list_firewall_rules(&self) -> Result<Vec<FirewallRuleEntry>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, name, application_path, direction, action, profile, protocol, port, enabled, revision, owned_by_shieldplus, applied_in_windows
             FROM firewall_rule ORDER BY name ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let dir_s: String = row.get(3)?;
            let act_s: String = row.get(4)?;
            let prof_s: String = row.get(5)?;
            Ok(FirewallRuleEntry {
                id: row.get(0)?,
                name: row.get(1)?,
                application_path: row.get(2)?,
                direction: if dir_s == "inbound" {
                    FirewallDirection::Inbound
                } else {
                    FirewallDirection::Outbound
                },
                action: if act_s == "block" {
                    FirewallAction::Block
                } else {
                    FirewallAction::Allow
                },
                profile: match prof_s.as_str() {
                    "domain" => FirewallProfile::Domain,
                    "private" => FirewallProfile::Private,
                    "public" => FirewallProfile::Public,
                    _ => FirewallProfile::All,
                },
                protocol: row.get(6)?,
                port: row.get(7)?,
                enabled: row.get::<_, i64>(8)? != 0,
                revision: u64::try_from(row.get::<_, i64>(9)?).unwrap_or(1),
                owned_by_shieldplus: row.get::<_, i64>(10)? != 0,
                applied_in_windows: row.get::<_, i64>(11)? != 0,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Removes one `ShieldPlus` firewall rule from SQLite.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn delete_firewall_rule(&self, id: &str) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM firewall_rule WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Clears all ShieldPlus-owned firewall rules in SQLite after rollback.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn clear_firewall_rules(&self) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "DELETE FROM firewall_rule WHERE owned_by_shieldplus = 1",
            [],
        )?;
        Ok(())
    }

    /// Lists custom DNS rules.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn list_dns_rules(&self) -> Result<Vec<DnsRuleEntry>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, domain, action, category, source, enabled FROM dns_rule ORDER BY domain ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let act: String = row.get(2)?;
            Ok(DnsRuleEntry {
                id: row.get(0)?,
                domain: row.get(1)?,
                action: if act == "allow" {
                    DnsAction::Allow
                } else {
                    DnsAction::Block
                },
                category: row.get(3)?,
                source: row.get(4)?,
                enabled: row.get::<_, i64>(5)? != 0,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Adds a custom DNS rule.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn add_dns_rule(&self, rule: &DnsRuleEntry) -> Result<(), StorageError> {
        let act = match rule.action {
            DnsAction::Allow => "allow",
            DnsAction::Block => "block",
        };
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO dns_rule (id, domain, action, category, source, enabled)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                rule.id,
                rule.domain,
                act,
                rule.category,
                rule.source,
                i64::from(rule.enabled),
            ],
        )?;
        Ok(())
    }

    /// Deletes a DNS rule by ID.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn remove_dns_rule(&self, id: &str) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM dns_rule WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// Loads local parental filtering policy or returns default disabled state.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL/JSON failure.
    pub fn get_parental_policy(&self) -> Result<ParentalFilterPolicy, StorageError> {
        let conn = self.lock_conn()?;
        let json: Option<String> = conn
            .query_row(
                "SELECT policy_json FROM parental_policy WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(json) = json {
            Ok(serde_json::from_str(&json)?)
        } else {
            Ok(ParentalFilterPolicy {
                enabled: false,
                blocked_categories: Vec::new(),
                custom_blocked_domains: Vec::new(),
                allowed_exceptions: Vec::new(),
                revision: 1,
                scope_note: "Applies via local ShieldPlus DNS policy and optional browser extension only; does not intercept DoH/VPN traffic."
                    .to_owned(),
            })
        }
    }

    /// Persists local parental filtering policy with optimistic revision increment.
    ///
    /// # Errors
    /// Returns `StorageError::RevisionConflict` when stale.
    pub fn save_parental_policy(
        &self,
        policy: &ParentalFilterPolicy,
    ) -> Result<ParentalFilterPolicy, StorageError> {
        let now = sqlite_int(now_unix_seconds()?)?;
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let current_rev: Option<i64> = tx
            .query_row(
                "SELECT revision FROM parental_policy WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .optional()?;
        let current = current_rev.and_then(|r| u64::try_from(r).ok()).unwrap_or(1);
        if policy.revision != current {
            return Err(StorageError::RevisionConflict);
        }
        let mut next = policy.clone();
        next.revision = current + 1;
        let json = serde_json::to_string(&next)?;
        tx.execute(
            "INSERT INTO parental_policy (id, policy_json, revision, updated_at)
             VALUES (1, ?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET policy_json = excluded.policy_json, revision = excluded.revision, updated_at = excluded.updated_at",
            params![json, sqlite_int(next.revision)?, now],
        )?;
        tx.commit()?;
        Ok(next)
    }

    /// Saves a behavioral alert.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn record_behavioral_alert(&self, alert: &BehavioralAlert) -> Result<(), StorageError> {
        let cat = match alert.category {
            BehavioralCategory::RansomwareBurst => "ransomwareBurst",
            BehavioralCategory::CryptominingHeuristic => "cryptominingHeuristic",
            BehavioralCategory::PersistenceChange => "persistenceChange",
        };
        let sev = match alert.severity {
            AlertSeverity::Low => "low",
            AlertSeverity::Medium => "medium",
            AlertSeverity::High => "high",
        };
        let status = behavioral_status_name(alert.status);
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO behavioral_alert (
                id, category, severity, confidence_percent, process_name, process_id, target_path,
                evidence, heuristic_note, created_at, status
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                alert.id,
                cat,
                sev,
                i64::from(alert.confidence_percent),
                alert.process_name,
                alert.process_id.map(i64::from),
                alert.target_path,
                alert.evidence,
                alert.heuristic_note,
                sqlite_int(alert.created_at_unix_seconds)?,
                status,
            ],
        )?;
        Ok(())
    }

    /// Lists behavioral alerts newest first.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn list_behavioral_alerts(&self) -> Result<Vec<BehavioralAlert>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, category, severity, confidence_percent, process_name, process_id, target_path,
                    evidence, heuristic_note, created_at, status
             FROM behavioral_alert ORDER BY created_at DESC LIMIT 100",
        )?;
        let rows = stmt.query_map([], |row| {
            let cat_s: String = row.get(1)?;
            let sev_s: String = row.get(2)?;
            let st_s: String = row.get(10)?;
            Ok(BehavioralAlert {
                id: row.get(0)?,
                category: match cat_s.as_str() {
                    "cryptominingHeuristic" => BehavioralCategory::CryptominingHeuristic,
                    "persistenceChange" => BehavioralCategory::PersistenceChange,
                    _ => BehavioralCategory::RansomwareBurst,
                },
                severity: match sev_s.as_str() {
                    "high" => AlertSeverity::High,
                    "medium" => AlertSeverity::Medium,
                    _ => AlertSeverity::Low,
                },
                confidence_percent: u8::try_from(row.get::<_, i64>(3)?).unwrap_or(0),
                process_name: row.get(4)?,
                process_id: row
                    .get::<_, Option<i64>>(5)?
                    .and_then(|v| u32::try_from(v).ok()),
                target_path: row.get(6)?,
                evidence: row.get(7)?,
                heuristic_note: row.get(8)?,
                created_at_unix_seconds: u64::try_from(row.get::<_, i64>(9)?).unwrap_or(0),
                status: match st_s.as_str() {
                    "dismissed" => BehavioralAlertStatus::Dismissed,
                    "quarantined" => BehavioralAlertStatus::Quarantined,
                    "restored" => BehavioralAlertStatus::Restored,
                    _ => BehavioralAlertStatus::Open,
                },
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Updates a behavioral alert status.
    ///
    /// # Errors
    /// Returns `StorageError::NotFound` if absent.
    pub fn update_behavioral_alert_status(
        &self,
        id: &str,
        status: BehavioralAlertStatus,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        let changed = conn.execute(
            "UPDATE behavioral_alert SET status = ?2 WHERE id = ?1",
            params![id, behavioral_status_name(status)],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound);
        }
        Ok(())
    }

    /// Records a maintenance job outcome.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn record_maintenance_job(
        &self,
        kind: &str,
        summary: &str,
        bytes_affected: u64,
    ) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO maintenance_job (id, kind, summary, bytes_affected, timestamp)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                format!("maint-{}", Uuid::new_v4()),
                kind,
                summary,
                sqlite_int(bytes_affected)?,
                sqlite_int(now_unix_seconds()?)?,
            ],
        )?;
        Ok(())
    }

    /// Records a correlated security activity event.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn record_event(
        &self,
        category: &str,
        severity: &str,
        title: &str,
        summary: &str,
        correlation_id: &str,
        details: &str,
    ) -> Result<(), StorageError> {
        let now = sqlite_int(now_unix_seconds()?)?;
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO event (id, timestamp, category, severity, title, summary, correlation_id, redacted_details_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                format!("evt-{}", Uuid::new_v4()),
                now,
                category,
                severity,
                title,
                summary,
                correlation_id,
                redact_sensitive_paths(details),
            ],
        )?;
        Ok(())
    }

    /// Lists paginated activity events filtered by optional category.
    ///
    /// # Errors
    /// Returns `StorageError::PageOutOfRange` when `page > SCAN_HISTORY_MAX_PAGE`.
    pub fn list_events(
        &self,
        category: Option<&str>,
        page: u32,
    ) -> Result<ActivityEventsPage, StorageError> {
        if page > SCAN_HISTORY_MAX_PAGE {
            return Err(StorageError::PageOutOfRange);
        }
        let offset = i64::from(page)
            .checked_mul(i64::from(EVENT_PAGE_SIZE))
            .ok_or(StorageError::IntegerRange)?;
        let conn = self.lock_conn()?;
        let mut entries = Vec::with_capacity(EVENT_PAGE_SIZE as usize);
        let mut has_more = false;
        if let Some(cat) = category.filter(|c| !c.is_empty() && *c != "all") {
            let mut stmt = conn.prepare_cached(
                "SELECT id, timestamp, category, severity, title, summary, correlation_id, redacted_details_json
                 FROM event WHERE category = ?1 ORDER BY timestamp DESC, rowid DESC LIMIT ?2 OFFSET ?3",
            )?;
            let mut rows = stmt.query(params![cat, i64::from(EVENT_PAGE_SIZE + 1), offset])?;
            collect_event_rows(&mut rows, &mut entries, &mut has_more)?;
        } else {
            let mut stmt = conn.prepare_cached(
                "SELECT id, timestamp, category, severity, title, summary, correlation_id, redacted_details_json
                 FROM event ORDER BY timestamp DESC, rowid DESC LIMIT ?1 OFFSET ?2",
            )?;
            let mut rows = stmt.query(params![i64::from(EVENT_PAGE_SIZE + 1), offset])?;
            collect_event_rows(&mut rows, &mut entries, &mut has_more)?;
        }
        Ok(ActivityEventsPage {
            entries,
            page,
            has_more,
        })
    }

    /// Pushes a non-promotional notification item.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn push_notification(
        &self,
        severity: &str,
        title: &str,
        body: &str,
        action_route: &str,
    ) -> Result<(), StorageError> {
        let now = sqlite_int(now_unix_seconds()?)?;
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO notification (id, timestamp, severity, title, body, action_route, read)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0)",
            params![
                format!("ntf-{}", Uuid::new_v4()),
                now,
                severity,
                title,
                body,
                action_route,
            ],
        )?;
        Ok(())
    }

    /// Lists notifications newest first.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn list_notifications(&self) -> Result<Vec<NotificationItem>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, timestamp, severity, title, body, action_route, read
             FROM notification ORDER BY timestamp DESC, rowid DESC LIMIT 50",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(NotificationItem {
                id: row.get(0)?,
                timestamp_unix_seconds: u64::try_from(row.get::<_, i64>(1)?).unwrap_or(0),
                severity: row.get(2)?,
                title: row.get(3)?,
                body: row.get(4)?,
                action_route: row.get(5)?,
                read: row.get::<_, i64>(6)? != 0,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Marks one notification as read.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn mark_notification_read(&self, id: &str) -> Result<(), StorageError> {
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE notification SET read = 1 WHERE id = ?1",
            params![id],
        )?;
        Ok(())
    }

    /// Loads persisted application settings or returns documented defaults.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL/JSON failure.
    pub fn get_settings(&self) -> Result<AppSettings, StorageError> {
        let conn = self.lock_conn()?;
        let row: Option<(String, i64)> = conn
            .query_row(
                "SELECT value_json, revision FROM settings WHERE key = 'app_settings'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        match row {
            Some((json, rev)) => {
                let mut settings: AppSettings = serde_json::from_str(&json)?;
                settings.revision = u64::try_from(rev).unwrap_or(1);
                Ok(settings)
            }
            None => Ok(AppSettings::default()),
        }
    }

    /// Applies validated settings patch with optimistic revision checking.
    ///
    /// # Errors
    /// Returns `StorageError::RevisionConflict` if `expected_revision` mismatches current state.
    pub fn update_settings(
        &self,
        patch: &SettingsPatch,
        expected_revision: u64,
    ) -> Result<AppSettings, StorageError> {
        let now = sqlite_int(now_unix_seconds()?)?;
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let existing: Option<(String, i64)> = tx
            .query_row(
                "SELECT value_json, revision FROM settings WHERE key = 'app_settings'",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let (mut current, current_rev) = match existing {
            Some((json, rev)) => (
                serde_json::from_str::<AppSettings>(&json)?,
                u64::try_from(rev).unwrap_or(1),
            ),
            None => (AppSettings::default(), 1),
        };
        if expected_revision != current_rev {
            return Err(StorageError::RevisionConflict);
        }
        if let Some(theme) = &patch.theme
            && matches!(theme.as_str(), "system" | "light" | "dark")
        {
            current.theme.clone_from(theme);
        }
        if let Some(lang) = &patch.language
            && matches!(lang.as_str(), "en" | "id")
        {
            current.language.clone_from(lang);
        }
        if let Some(v) = patch.close_to_tray {
            current.close_to_tray = v;
        }
        if let Some(v) = patch.auto_quarantine {
            current.auto_quarantine = v;
        }
        if let Some(v) = patch.usb_policy {
            current.usb_policy = v;
        }
        if let Some(v) = patch.resource_profile {
            current.resource_profile = v;
        }
        if let Some(v) = patch.smart_scan_enabled {
            current.smart_scan_enabled = v;
        }
        if let Some(v) = patch.dns_protection_enabled {
            current.dns_protection_enabled = v;
        }
        if let Some(v) = patch.monitoring_enabled {
            current.monitoring_enabled = v;
        }
        if let Some(v) = patch.ransomware_monitoring_enabled {
            current.ransomware_monitoring_enabled = v;
        }
        current.revision = current_rev + 1;
        let json = serde_json::to_string(&current)?;
        tx.execute(
            "INSERT INTO settings (key, value_json, revision, updated_at)
             VALUES ('app_settings', ?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, revision = excluded.revision, updated_at = excluded.updated_at",
            params![json, sqlite_int(current.revision)?, now],
        )?;
        tx.commit()?;
        Ok(current)
    }

    /// Reads the current optimistic policy revision for `key` (defaults to 1).
    ///
    /// # Errors
    /// Returns `StorageError` on SQL failure.
    pub fn policy_revision(&self, key: &str) -> Result<u64, StorageError> {
        let conn = self.lock_conn()?;
        let rev: Option<i64> = conn
            .query_row(
                "SELECT revision FROM settings WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()?;
        Ok(rev.and_then(|v| u64::try_from(v).ok()).unwrap_or(1))
    }

    /// Saves or updates an approved host integrity baseline entry (`E12-F02`).
    ///
    /// # Errors
    /// Returns `StorageError` on SQL or integer range failures.
    pub fn upsert_integrity_baseline(
        &self,
        entry: &IntegrityBaselineEntry,
    ) -> Result<(), StorageError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute(
            "INSERT INTO integrity_baseline (
                id, path, sha256, size_bytes, signature_status, publisher, status, approved_at, last_checked_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
            ON CONFLICT(path) DO UPDATE SET
                id = excluded.id,
                sha256 = excluded.sha256,
                size_bytes = excluded.size_bytes,
                signature_status = excluded.signature_status,
                publisher = excluded.publisher,
                status = excluded.status,
                approved_at = excluded.approved_at,
                last_checked_at = excluded.last_checked_at",
            params![
                entry.id,
                entry.path,
                entry.sha256,
                sqlite_int(entry.size_bytes)?,
                sig_status_name(entry.signature_status),
                entry.publisher,
                baseline_status_name(entry.status),
                sqlite_int(entry.approved_at_unix_seconds)?,
                sqlite_int(entry.last_checked_unix_seconds)?,
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Lists all configured host integrity baselines ordered by approval time (`E12-F02`).
    ///
    /// # Errors
    /// Returns `StorageError` on SQL query failures.
    pub fn list_integrity_baselines(&self) -> Result<Vec<IntegrityBaselineEntry>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, path, sha256, size_bytes, signature_status, publisher, status, approved_at, last_checked_at
             FROM integrity_baseline
             ORDER BY approved_at DESC, path ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let sig_s: String = row.get(4)?;
            let status_s: String = row.get(6)?;
            Ok(IntegrityBaselineEntry {
                id: row.get(0)?,
                path: row.get(1)?,
                sha256: row.get(2)?,
                size_bytes: u64::try_from(row.get::<_, i64>(3)?).unwrap_or(0),
                signature_status: parse_sig_status(&sig_s),
                publisher: row.get(5)?,
                status: parse_baseline_status(&status_s),
                approved_at_unix_seconds: u64::try_from(row.get::<_, i64>(7)?).unwrap_or(0),
                last_checked_unix_seconds: u64::try_from(row.get::<_, i64>(8)?).unwrap_or(0),
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Updates status and signature trust metadata of an integrity baseline (`E12-F02`).
    ///
    /// # Errors
    /// Returns `StorageError` if row not found or SQL fails.
    pub fn update_integrity_baseline_status(
        &self,
        id: &str,
        status: IntegrityBaselineStatus,
        signature_status: SignatureTrustStatus,
        checked_at_unix_seconds: u64,
    ) -> Result<(), StorageError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let affected = tx.execute(
            "UPDATE integrity_baseline SET status = ?1, signature_status = ?2, last_checked_at = ?3 WHERE id = ?4",
            params![
                baseline_status_name(status),
                sig_status_name(signature_status),
                sqlite_int(checked_at_unix_seconds)?,
                id,
            ],
        )?;
        if affected == 0 {
            return Err(StorageError::NotFound);
        }
        tx.commit()?;
        Ok(())
    }

    /// Deletes a host integrity baseline entry by ID (`E12-F02`).
    ///
    /// # Errors
    /// Returns `StorageError` if missing or SQL fails.
    pub fn remove_integrity_baseline(&self, id: &str) -> Result<(), StorageError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let affected = tx.execute("DELETE FROM integrity_baseline WHERE id = ?1", params![id])?;
        if affected == 0 {
            return Err(StorageError::NotFound);
        }
        tx.commit()?;
        Ok(())
    }

    /// Saves the canary configuration while preserving the last observed alert.
    ///
    /// # Errors
    /// Returns `StorageError` on SQL or serialization failure.
    pub fn save_canary_state(&self, state: &CanaryState) -> Result<(), StorageError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let files_json = serde_json::to_string(&state.canary_files)?;
        let last_event = state.last_event_unix_seconds.map(sqlite_int).transpose()?;
        tx.execute(
            "INSERT INTO canary_state (
                id, enabled, directory, canary_files_json, status, last_event_unix, last_event_detail
            ) VALUES ('default', ?1, ?2, ?3, ?4, ?5, ?6)
            ON CONFLICT(id) DO UPDATE SET
                enabled = excluded.enabled,
                directory = excluded.directory,
                canary_files_json = excluded.canary_files_json,
                status = excluded.status",
            params![
                i64::from(state.enabled),
                state.directory,
                files_json,
                canary_status_name(state.status),
                last_event,
                state.last_event_detail,
            ],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Loads the synthetic canary decoy state (`E12-F03`).
    ///
    /// # Errors
    /// Returns `StorageError` on SQL or JSON error.
    pub fn get_canary_state(&self) -> Result<CanaryState, StorageError> {
        let conn = self.lock_conn()?;
        let row: Option<CanaryState> = conn
            .query_row(
                "SELECT enabled, directory, canary_files_json, status, last_event_unix, last_event_detail
                 FROM canary_state WHERE id = 'default'",
                [],
                |r| {
                    let enabled: i64 = r.get(0)?;
                    let files_json: String = r.get(2)?;
                    let status_s: String = r.get(3)?;
                    let last_unix: Option<i64> = r.get(4)?;
                    let canary_files: Vec<String> = serde_json::from_str(&files_json).unwrap_or_default();
                    Ok(CanaryState {
                        enabled: enabled != 0,
                        directory: r.get(1)?,
                        canary_files,
                        status: parse_canary_status(&status_s),
                        last_event_unix_seconds: last_unix.and_then(|v| u64::try_from(v).ok()),
                        last_event_detail: r.get(5)?,
                    })
                },
            )
            .optional()?;
        Ok(row.unwrap_or(CanaryState {
            enabled: false,
            directory: None,
            canary_files: Vec::new(),
            status: CanaryStatus::Inactive,
            last_event_unix_seconds: None,
            last_event_detail: None,
        }))
    }

    /// Latches one alert for the observed marker set while it is still armed.
    ///
    /// # Errors
    /// Returns `StorageError` on serialization or database failure.
    pub fn record_canary_change(
        &self,
        armed: &CanaryState,
        now: u64,
        detail: &str,
    ) -> Result<bool, StorageError> {
        let files = serde_json::to_string(&armed.canary_files)?;
        let updated = self.lock_conn()?.execute(
            "UPDATE canary_state SET status = 'triggeredAlert',
                 last_event_unix = ?1, last_event_detail = ?2
             WHERE id = 'default' AND enabled = 1 AND status = 'armedAlertOnly'
                 AND directory = ?3 AND canary_files_json = ?4",
            params![sqlite_int(now)?, detail, armed.directory, files],
        )?;
        Ok(updated == 1)
    }

    /// Records and deduplicates a detection across engines/monitors using SHA-256 or path (`E12-F05`).
    ///
    /// # Errors
    /// Returns `StorageError` on SQL or JSON failures.
    pub fn record_correlated_finding(
        &self,
        subject_path: &str,
        sha256: Option<&str>,
        engine: &str,
        signature: &str,
        severity: &str,
        seen_unix_seconds: u64,
    ) -> Result<(), StorageError> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let dedup_key = sha256.filter(|s| !s.trim().is_empty()).map_or_else(
            || subject_path.to_ascii_lowercase(),
            str::to_ascii_lowercase,
        );
        let existing: Option<(String, String, String, i64)> = tx
            .query_row(
                "SELECT id, engines_json, severity, hit_count FROM correlated_threat WHERE dedup_key = ?1",
                params![dedup_key],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .optional()?;

        let seen_i64 = sqlite_int(seen_unix_seconds)?;
        if let Some((id, engines_json, prev_sev, hit_count)) = existing {
            let mut engines: Vec<String> = serde_json::from_str(&engines_json).unwrap_or_default();
            if !engines.iter().any(|e| e.eq_ignore_ascii_case(engine)) {
                engines.push(engine.to_owned());
            }
            let merged_sev = max_severity(&prev_sev, severity).to_owned();
            let new_hits = hit_count.saturating_add(1);
            let summary = format!("{signature} observed by {engine}");
            tx.execute(
                "UPDATE correlated_threat
                 SET subject_path = CASE WHEN ?6 >= last_seen_unix THEN ?1 ELSE subject_path END,
                     sha256 = COALESCE(?2, sha256), engines_json = ?3, severity = ?4, hit_count = ?5,
                     first_seen_unix = MIN(first_seen_unix, ?6), last_seen_unix = MAX(last_seen_unix, ?6),
                     summary = CASE WHEN ?6 >= last_seen_unix THEN ?7 ELSE summary END
                 WHERE id = ?8",
                params![
                    subject_path,
                    sha256,
                    serde_json::to_string(&engines)?,
                    merged_sev,
                    new_hits,
                    seen_i64,
                    summary,
                    id,
                ],
            )?;
        } else {
            let id = format!("corr-{}", Uuid::new_v4());
            let engines = vec![engine.to_owned()];
            let summary = format!("{signature} observed by {engine}");
            tx.execute(
                "INSERT INTO correlated_threat (
                    id, dedup_key, subject_path, sha256, engines_json, severity, hit_count,
                    first_seen_unix, last_seen_unix, summary
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7, ?7, ?8)",
                params![
                    id,
                    dedup_key,
                    subject_path,
                    sha256,
                    serde_json::to_string(&engines)?,
                    severity,
                    seen_i64,
                    summary,
                ],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Lists deduplicated cross-engine threat correlation records newest-first (`E12-F05`).
    ///
    /// # Errors
    /// Returns `StorageError` on SQL or JSON error.
    pub fn list_correlated_threats(
        &self,
        limit: u32,
    ) -> Result<Vec<CorrelatedThreatRecord>, StorageError> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, dedup_key, subject_path, sha256, engines_json, severity, hit_count,
                    first_seen_unix, last_seen_unix, summary
             FROM correlated_threat
             ORDER BY last_seen_unix DESC, id
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![i64::from(limit.min(200))], |row| {
            let eng_s: String = row.get(4)?;
            let engines: Vec<String> = serde_json::from_str(&eng_s).unwrap_or_default();
            Ok(CorrelatedThreatRecord {
                id: row.get(0)?,
                dedup_key: row.get(1)?,
                subject_path: row.get(2)?,
                sha256: row.get(3)?,
                engines,
                severity: row.get(5)?,
                hit_count: u32::try_from(row.get::<_, i64>(6)?).unwrap_or(1),
                first_seen_unix_seconds: u64::try_from(row.get::<_, i64>(7)?).unwrap_or(0),
                last_seen_unix_seconds: u64::try_from(row.get::<_, i64>(8)?).unwrap_or(0),
                summary: row.get(9)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    fn lock_conn(&self) -> Result<std::sync::MutexGuard<'_, Connection>, StorageError> {
        self.connection.lock().map_err(|_| StorageError::Poisoned)
    }
}

/// Redacts local user profile directory names before writing or exporting logs/events.
#[must_use]
pub fn redact_sensitive_paths(input: &str) -> String {
    let mut out = input.to_owned();
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        let p = profile.to_string_lossy();
        if !p.is_empty() {
            out = out.replace(p.as_ref(), "<USERPROFILE>");
        }
    }
    out
}

fn collect_event_rows(
    rows: &mut rusqlite::Rows<'_>,
    entries: &mut Vec<ActivityEvent>,
    has_more: &mut bool,
) -> Result<(), StorageError> {
    while let Some(row) = rows.next()? {
        if entries.len() == EVENT_PAGE_SIZE as usize {
            *has_more = true;
            break;
        }
        entries.push(ActivityEvent {
            id: row.get(0)?,
            timestamp_unix_seconds: unsigned_int(row.get(1)?)?,
            category: row.get(2)?,
            severity: row.get(3)?,
            title: row.get(4)?,
            summary: row.get(5)?,
            correlation_id: row.get(6)?,
            redacted_details: row.get(7)?,
        });
    }
    Ok(())
}

fn bump_policy_revision(
    tx: &rusqlite::Transaction<'_>,
    key: &str,
    expected: u64,
    now: i64,
) -> Result<u64, StorageError> {
    let current: Option<i64> = tx
        .query_row(
            "SELECT revision FROM settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()?;
    let rev = current.and_then(|v| u64::try_from(v).ok()).unwrap_or(1);
    if expected != rev {
        return Err(StorageError::RevisionConflict);
    }
    let next = rev + 1;
    tx.execute(
        "INSERT INTO settings (key, value_json, revision, updated_at)
         VALUES (?1, '{}', ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET revision = excluded.revision, updated_at = excluded.updated_at",
        params![key, sqlite_int(next)?, now],
    )?;
    Ok(next)
}

fn map_quarantine_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<QuarantineItem> {
    let engine_s: String = row.get(5)?;
    let state_s: String = row.get(7)?;
    Ok(QuarantineItem {
        id: row.get(0)?,
        vault_id: row.get(1)?,
        original_path: row.get(2)?,
        sha256: row.get(3)?,
        size_bytes: u64::try_from(row.get::<_, i64>(4)?).unwrap_or(0),
        engine: if engine_s == "yaraX" {
            ScanEngine::YaraX
        } else {
            ScanEngine::ClamAv
        },
        signature: row.get(6)?,
        state: match state_s.as_str() {
            "isolated" => QuarantineState::Isolated,
            "restored" => QuarantineState::Restored,
            "deleted" => QuarantineState::Deleted,
            "failed" => QuarantineState::Failed,
            _ => QuarantineState::Pending,
        },
        created_at_unix_seconds: u64::try_from(row.get::<_, i64>(8)?).unwrap_or(0),
        restored_at_unix_seconds: row
            .get::<_, Option<i64>>(9)?
            .and_then(|v| u64::try_from(v).ok()),
    })
}

fn map_generation_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<UpdateGeneration> {
    let ch_s: String = row.get(1)?;
    Ok(UpdateGeneration {
        id: row.get(0)?,
        channel: parse_channel(&ch_s),
        version: row.get(2)?,
        signature_version: row
            .get::<_, Option<i64>>(3)?
            .and_then(|v| u32::try_from(v).ok()),
        source: row.get(4)?,
        manifest_hash: row.get(5)?,
        verified_at_unix_seconds: u64::try_from(row.get::<_, i64>(6)?).unwrap_or(0),
        active: row.get::<_, i64>(7)? != 0,
    })
}

fn decode_report(
    row: Option<(String, i64)>,
    max_length: i64,
) -> Result<Option<ScanReport>, StorageError> {
    match row {
        Some((_, length)) if length >= max_length => Err(StorageError::ReportTooLarge),
        Some((json, _)) => serde_json::from_str(&json).map(Some).map_err(Into::into),
        None => Ok(None),
    }
}

fn parse_status(status: &str) -> Result<ScanJobStatus, StorageError> {
    match status {
        "queued" => Ok(ScanJobStatus::Queued),
        "running" => Ok(ScanJobStatus::Running),
        "paused" => Ok(ScanJobStatus::Paused),
        "completed" => Ok(ScanJobStatus::Completed),
        "partial" => Ok(ScanJobStatus::Partial),
        "cancelled" => Ok(ScanJobStatus::Cancelled),
        "failed" => Ok(ScanJobStatus::Failed),
        _ => Err(StorageError::InvalidStatus(status.to_owned())),
    }
}

fn now_unix_seconds() -> Result<u64, StorageError> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| StorageError::Clock)?
        .as_secs())
}

fn sqlite_int(value: u64) -> Result<i64, StorageError> {
    i64::try_from(value).map_err(|_| StorageError::IntegerRange)
}

fn unsigned_int(value: i64) -> Result<u64, StorageError> {
    u64::try_from(value).map_err(|_| StorageError::InvalidStoredInteger)
}

fn status_name(status: ScanJobStatus) -> &'static str {
    match status {
        ScanJobStatus::Queued => "queued",
        ScanJobStatus::Preparing => "preparing",
        ScanJobStatus::Running => "running",
        ScanJobStatus::Pausing => "pausing",
        ScanJobStatus::Paused => "paused",
        ScanJobStatus::Resuming => "resuming",
        ScanJobStatus::Cancelling => "cancelling",
        ScanJobStatus::Completed => "completed",
        ScanJobStatus::Partial => "partial",
        ScanJobStatus::Cancelled => "cancelled",
        ScanJobStatus::Failed => "failed",
    }
}

fn mode_name(mode: ScanMode) -> &'static str {
    match mode {
        ScanMode::Quick => "quick",
        ScanMode::Full => "full",
        ScanMode::Custom => "custom",
        ScanMode::Smart => "smart",
        ScanMode::Removable => "removable",
        ScanMode::Scheduled => "scheduled",
        ScanMode::Realtime => "realtime",
    }
}

fn parse_mode(mode: &str) -> ScanMode {
    match mode {
        "full" => ScanMode::Full,
        "custom" => ScanMode::Custom,
        "smart" => ScanMode::Smart,
        "removable" => ScanMode::Removable,
        "scheduled" => ScanMode::Scheduled,
        "realtime" => ScanMode::Realtime,
        _ => ScanMode::Quick,
    }
}

fn engine_name(engine: ScanEngine) -> &'static str {
    match engine {
        ScanEngine::ClamAv => "clamAv",
        ScanEngine::YaraX => "yaraX",
    }
}

fn channel_name(channel: UpdateChannel) -> &'static str {
    match channel {
        UpdateChannel::ClamAv => "clamAv",
        UpdateChannel::ClamAvEngine => "clamAvEngine",
        UpdateChannel::YaraRules => "yaraRules",
        UpdateChannel::ThreatFeed => "threatFeed",
        UpdateChannel::VulnerabilityFeed => "vulnerabilityFeed",
        UpdateChannel::Application => "application",
    }
}

fn parse_channel(s: &str) -> UpdateChannel {
    match s {
        "clamAvEngine" => UpdateChannel::ClamAvEngine,
        "yaraRules" => UpdateChannel::YaraRules,
        "threatFeed" => UpdateChannel::ThreatFeed,
        "vulnerabilityFeed" => UpdateChannel::VulnerabilityFeed,
        "application" => UpdateChannel::Application,
        _ => UpdateChannel::ClamAv,
    }
}

fn channel_state_name(state: ChannelCheckState) -> &'static str {
    match state {
        ChannelCheckState::NeverChecked => "neverChecked",
        ChannelCheckState::Checking => "checking",
        ChannelCheckState::UpToDate => "upToDate",
        ChannelCheckState::UpdateAvailable => "updateAvailable",
        ChannelCheckState::Downloading => "downloading",
        ChannelCheckState::Verifying => "verifying",
        ChannelCheckState::Installing => "installing",
        ChannelCheckState::Reloading => "reloading",
        ChannelCheckState::RestartRequired => "restartRequired",
        ChannelCheckState::UpdateCompleted => "updateCompleted",
        ChannelCheckState::CheckFailed => "checkFailed",
        ChannelCheckState::UpdateFailed => "updateFailed",
        ChannelCheckState::Offline => "offline",
        ChannelCheckState::Unavailable => "unavailable",
    }
}

fn parse_channel_state(raw: &str) -> ChannelCheckState {
    match raw {
        "checking" => ChannelCheckState::Checking,
        "upToDate" => ChannelCheckState::UpToDate,
        "updateAvailable" => ChannelCheckState::UpdateAvailable,
        "downloading" => ChannelCheckState::Downloading,
        "verifying" => ChannelCheckState::Verifying,
        "installing" => ChannelCheckState::Installing,
        "reloading" => ChannelCheckState::Reloading,
        "restartRequired" => ChannelCheckState::RestartRequired,
        "updateCompleted" => ChannelCheckState::UpdateCompleted,
        "checkFailed" => ChannelCheckState::CheckFailed,
        "updateFailed" => ChannelCheckState::UpdateFailed,
        "offline" => ChannelCheckState::Offline,
        "unavailable" => ChannelCheckState::Unavailable,
        _ => ChannelCheckState::NeverChecked,
    }
}

fn behavioral_status_name(status: BehavioralAlertStatus) -> &'static str {
    match status {
        BehavioralAlertStatus::Open => "open",
        BehavioralAlertStatus::Dismissed => "dismissed",
        BehavioralAlertStatus::Quarantined => "quarantined",
        BehavioralAlertStatus::Restored => "restored",
    }
}

fn sig_status_name(status: SignatureTrustStatus) -> &'static str {
    match status {
        SignatureTrustStatus::Verified => "verified",
        SignatureTrustStatus::Unsigned => "unsigned",
        SignatureTrustStatus::Untrusted => "untrusted",
        SignatureTrustStatus::Revoked => "revoked",
        SignatureTrustStatus::Unknown => "unknown",
    }
}

fn parse_sig_status(raw: &str) -> SignatureTrustStatus {
    match raw {
        "verified" => SignatureTrustStatus::Verified,
        "unsigned" => SignatureTrustStatus::Unsigned,
        "untrusted" => SignatureTrustStatus::Untrusted,
        "revoked" => SignatureTrustStatus::Revoked,
        _ => SignatureTrustStatus::Unknown,
    }
}

fn baseline_status_name(status: IntegrityBaselineStatus) -> &'static str {
    match status {
        IntegrityBaselineStatus::Healthy => "healthy",
        IntegrityBaselineStatus::ModifiedHash => "modifiedHash",
        IntegrityBaselineStatus::SignatureChanged => "signatureChanged",
        IntegrityBaselineStatus::Missing => "missing",
        IntegrityBaselineStatus::Unknown => "unknown",
    }
}

fn parse_baseline_status(raw: &str) -> IntegrityBaselineStatus {
    match raw {
        "healthy" => IntegrityBaselineStatus::Healthy,
        "modifiedHash" => IntegrityBaselineStatus::ModifiedHash,
        "signatureChanged" => IntegrityBaselineStatus::SignatureChanged,
        "missing" => IntegrityBaselineStatus::Missing,
        _ => IntegrityBaselineStatus::Unknown,
    }
}

fn canary_status_name(status: CanaryStatus) -> &'static str {
    match status {
        CanaryStatus::Inactive => "inactive",
        CanaryStatus::ArmedAlertOnly => "armedAlertOnly",
        CanaryStatus::TriggeredAlert => "triggeredAlert",
        CanaryStatus::BlockedOrMissing => "blockedOrMissing",
        CanaryStatus::Unknown => "unknown",
    }
}

fn parse_canary_status(raw: &str) -> CanaryStatus {
    match raw {
        "armedAlertOnly" => CanaryStatus::ArmedAlertOnly,
        "triggeredAlert" => CanaryStatus::TriggeredAlert,
        "blockedOrMissing" => CanaryStatus::BlockedOrMissing,
        "unknown" => CanaryStatus::Unknown,
        _ => CanaryStatus::Inactive,
    }
}

fn severity_rank(sev: &str) -> u8 {
    match sev {
        "critical" => 4,
        "high" => 3,
        "medium" => 2,
        "low" => 1,
        _ => 0,
    }
}

fn max_severity<'a>(a: &'a str, b: &'a str) -> &'a str {
    if severity_rank(b) > severity_rank(a) {
        b
    } else {
        a
    }
}
