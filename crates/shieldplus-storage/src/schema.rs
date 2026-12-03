use rusqlite::Transaction;

pub const CURRENT_SCHEMA_VERSION: i64 = 4;

/// Applies schema migrations inside an active `IMMEDIATE` SQLite transaction.
pub(crate) fn apply_migrations(tx: &Transaction<'_>, current: i64) -> rusqlite::Result<()> {
    if current < 1 {
        migrate_v1(tx)?;
    }
    if current < 2 {
        migrate_v2(tx)?;
    }
    if current < 3 {
        migrate_v3(tx)?;
    }
    if current < 4 {
        migrate_v4(tx)?;
    }
    Ok(())
}

fn migrate_v1(tx: &Transaction<'_>) -> rusqlite::Result<()> {
    tx.execute_batch(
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
    )
}

#[allow(clippy::too_many_lines)]
fn migrate_v2(tx: &Transaction<'_>) -> rusqlite::Result<()> {
    tx.execute_batch(
            "CREATE TABLE quarantine (
                id TEXT PRIMARY KEY NOT NULL,
                detection_id INTEGER REFERENCES detection(id) ON DELETE SET NULL,
                vault_id TEXT UNIQUE NOT NULL,
                original_path TEXT NOT NULL,
                sha256 TEXT NOT NULL,
                size INTEGER NOT NULL CHECK(size >= 0),
                engine TEXT NOT NULL,
                signature TEXT NOT NULL,
                state TEXT NOT NULL CHECK(state IN ('pending', 'isolated', 'restored', 'deleted', 'failed')),
                created_at INTEGER NOT NULL,
                restored_at INTEGER
            );
            CREATE INDEX idx_quarantine_state ON quarantine(state);

            CREATE TABLE action_journal (
                id TEXT PRIMARY KEY NOT NULL,
                kind TEXT NOT NULL,
                target_id TEXT NOT NULL,
                state TEXT NOT NULL CHECK(state IN ('pending', 'committed', 'rolledBack', 'failed')),
                payload_json TEXT NOT NULL,
                correlation_id TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );
            CREATE INDEX idx_action_journal_state ON action_journal(state);

            CREATE TABLE exclusion (
                id TEXT PRIMARY KEY NOT NULL,
                kind TEXT NOT NULL,
                value TEXT NOT NULL,
                reason TEXT NOT NULL,
                actor TEXT NOT NULL,
                revision INTEGER NOT NULL CHECK(revision >= 1),
                created_at INTEGER NOT NULL
            );

            CREATE TABLE engine_generation (
                id TEXT PRIMARY KEY NOT NULL,
                channel TEXT NOT NULL,
                version TEXT NOT NULL,
                signature_version INTEGER,
                source TEXT NOT NULL,
                manifest_hash TEXT NOT NULL,
                verified_at INTEGER NOT NULL,
                active INTEGER NOT NULL CHECK(active IN (0, 1))
            );
            CREATE INDEX idx_engine_gen_channel ON engine_generation(channel, active);

            CREATE TABLE update_job (
                id TEXT PRIMARY KEY NOT NULL,
                channel TEXT NOT NULL,
                version TEXT NOT NULL,
                state TEXT NOT NULL,
                message TEXT NOT NULL,
                reboot_required INTEGER NOT NULL CHECK(reboot_required IN (0, 1)),
                timestamp INTEGER NOT NULL
            );
            CREATE INDEX idx_update_job_ts ON update_job(timestamp DESC);

            CREATE TABLE smart_cache (
                file_identity TEXT PRIMARY KEY NOT NULL,
                volume_serial INTEGER NOT NULL,
                file_index INTEGER NOT NULL,
                size_bytes INTEGER NOT NULL,
                modified_unix_seconds INTEGER NOT NULL,
                sha256 TEXT NOT NULL,
                generation_key TEXT NOT NULL,
                verdict TEXT NOT NULL,
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE schedule (
                id TEXT PRIMARY KEY NOT NULL,
                name TEXT NOT NULL,
                mode TEXT NOT NULL,
                targets_json TEXT NOT NULL,
                cadence TEXT NOT NULL,
                hour_utc INTEGER NOT NULL,
                minute_utc INTEGER NOT NULL,
                weekday INTEGER,
                interval_hours INTEGER,
                timezone TEXT NOT NULL,
                missed_run_policy TEXT NOT NULL,
                next_run INTEGER NOT NULL,
                last_run INTEGER,
                last_occurrence_key TEXT,
                enabled INTEGER NOT NULL CHECK(enabled IN (0, 1))
            );

            CREATE TABLE firewall_rule (
                id TEXT PRIMARY KEY NOT NULL,
                name TEXT NOT NULL,
                application_path TEXT NOT NULL,
                direction TEXT NOT NULL,
                action TEXT NOT NULL,
                profile TEXT NOT NULL,
                protocol TEXT NOT NULL,
                port TEXT,
                enabled INTEGER NOT NULL CHECK(enabled IN (0, 1)),
                revision INTEGER NOT NULL CHECK(revision >= 1),
                owned_by_shieldplus INTEGER NOT NULL CHECK(owned_by_shieldplus IN (0, 1)),
                applied_in_windows INTEGER NOT NULL CHECK(applied_in_windows IN (0, 1))
            );

            CREATE TABLE dns_rule (
                id TEXT PRIMARY KEY NOT NULL,
                domain TEXT NOT NULL,
                action TEXT NOT NULL,
                category TEXT NOT NULL,
                source TEXT NOT NULL,
                enabled INTEGER NOT NULL CHECK(enabled IN (0, 1))
            );

            CREATE TABLE parental_policy (
                id INTEGER PRIMARY KEY CHECK(id = 1),
                policy_json TEXT NOT NULL,
                revision INTEGER NOT NULL CHECK(revision >= 1),
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE behavioral_alert (
                id TEXT PRIMARY KEY NOT NULL,
                category TEXT NOT NULL,
                severity TEXT NOT NULL,
                confidence_percent INTEGER NOT NULL,
                process_name TEXT NOT NULL,
                process_id INTEGER,
                target_path TEXT,
                evidence TEXT NOT NULL,
                heuristic_note TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                status TEXT NOT NULL
            );
            CREATE INDEX idx_behavioral_alert_ts ON behavioral_alert(created_at DESC);

            CREATE TABLE maintenance_job (
                id TEXT PRIMARY KEY NOT NULL,
                kind TEXT NOT NULL,
                summary TEXT NOT NULL,
                bytes_affected INTEGER NOT NULL,
                timestamp INTEGER NOT NULL
            );

            CREATE TABLE event (
                id TEXT PRIMARY KEY NOT NULL,
                timestamp INTEGER NOT NULL,
                category TEXT NOT NULL,
                severity TEXT NOT NULL,
                title TEXT NOT NULL,
                summary TEXT NOT NULL,
                correlation_id TEXT NOT NULL,
                redacted_details_json TEXT NOT NULL
            );
            CREATE INDEX idx_event_ts ON event(timestamp DESC, category);

            CREATE TABLE notification (
                id TEXT PRIMARY KEY NOT NULL,
                timestamp INTEGER NOT NULL,
                severity TEXT NOT NULL,
                title TEXT NOT NULL,
                body TEXT NOT NULL,
                action_route TEXT NOT NULL,
                read INTEGER NOT NULL CHECK(read IN (0, 1))
            );
            CREATE INDEX idx_notification_ts ON notification(timestamp DESC);

            CREATE TABLE settings (
                key TEXT PRIMARY KEY NOT NULL,
                value_json TEXT NOT NULL,
                revision INTEGER NOT NULL CHECK(revision >= 1),
                updated_at INTEGER NOT NULL
            );

            PRAGMA user_version = 2;",
    )
}

fn migrate_v3(tx: &Transaction<'_>) -> rusqlite::Result<()> {
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS integrity_baseline (
                id TEXT PRIMARY KEY NOT NULL,
                path TEXT NOT NULL UNIQUE,
                sha256 TEXT NOT NULL,
                size_bytes INTEGER NOT NULL,
                signature_status TEXT NOT NULL,
                publisher TEXT,
                status TEXT NOT NULL,
                approved_at INTEGER NOT NULL,
                last_checked_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS canary_state (
                id TEXT PRIMARY KEY NOT NULL,
                enabled INTEGER NOT NULL CHECK(enabled IN (0, 1)),
                directory TEXT,
                canary_files_json TEXT NOT NULL,
                status TEXT NOT NULL,
                last_event_unix INTEGER,
                last_event_detail TEXT
            );

            CREATE TABLE IF NOT EXISTS correlated_threat (
                id TEXT PRIMARY KEY NOT NULL,
                dedup_key TEXT NOT NULL UNIQUE,
                subject_path TEXT NOT NULL,
                sha256 TEXT,
                engines_json TEXT NOT NULL,
                severity TEXT NOT NULL,
                hit_count INTEGER NOT NULL CHECK(hit_count >= 1),
                first_seen_unix INTEGER NOT NULL,
                last_seen_unix INTEGER NOT NULL,
                summary TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_correlated_last_seen ON correlated_threat(last_seen_unix DESC);

            PRAGMA user_version = 3;",
    )?;
    Ok(())
}

fn migrate_v4(tx: &Transaction<'_>) -> rusqlite::Result<()> {
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS update_channel_state (
            channel TEXT PRIMARY KEY NOT NULL,
            display_name TEXT NOT NULL,
            installed_version TEXT,
            latest_version TEXT,
            last_checked INTEGER,
            last_installed INTEGER,
            state TEXT NOT NULL,
            source TEXT NOT NULL,
            verification_status TEXT NOT NULL,
            available_size_bytes INTEGER,
            release_notes TEXT,
            download_url TEXT,
            expected_sha256 TEXT,
            error_message TEXT,
            rollback_available INTEGER NOT NULL DEFAULT 0
        );
        PRAGMA user_version = 4;",
    )?;
    Ok(())
}
