use std::{
    error::Error,
    fmt,
    io::{self, BufRead, BufReader, Read},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    sync::mpsc::{self, Receiver, SyncSender},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use std::env;

use shieldplus_contracts::scan::{EngineOutcome, ScanIssue, ScanIssueKind};

const MAX_SIGNATURE_AGE: Duration = Duration::from_hours(168);
const MAX_SAVED_FINDINGS: usize = 100;
const MAX_SAVED_ISSUES: usize = 100;
const VERSION_PROBE_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_PROCESS_OUTPUT_BYTES: usize = 4_096;
const MAX_DIAGNOSTIC_CHARS: usize = 512;

#[derive(Debug)]
pub enum ClamAvError {
    InvalidConfiguration(&'static str),
    Io(io::Error),
    VersionUnavailable,
    VersionUnrecognized,
    VersionTimedOut,
}

impl fmt::Display for ClamAvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfiguration(message) => f.write_str(message),
            Self::Io(error) => write!(f, "ClamAV process failed: {error}"),
            Self::VersionUnavailable => f.write_str("ClamAV database version is unavailable."),
            Self::VersionUnrecognized => f.write_str("ClamAV returned an unrecognized version."),
            Self::VersionTimedOut => f.write_str("ClamAV version probe timed out."),
        }
    }
}

impl Error for ClamAvError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for ClamAvError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClamAvVersion {
    pub engine_version: String,
    pub database_version: u32,
    pub database_built_at: SystemTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClamAvLine {
    Scanned(String),
    Detection {
        path: String,
        signature: String,
    },
    Skipped {
        path: Option<String>,
        reason: String,
    },
    Error {
        path: Option<String>,
        reason: String,
    },
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanTermination {
    Completed,
    Cancelled,
    TimedOut,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClamAvFinding {
    pub path: String,
    pub signature: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClamAvProgress {
    pub current_path: Option<String>,
    pub scanned_files: u64,
    pub skipped_files: u64,
    pub detected_files: u64,
    pub error_files: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClamAvScanSummary {
    pub outcome: EngineOutcome,
    pub termination: ScanTermination,
    pub engine_version: String,
    pub database_version: u32,
    pub database_built_at: SystemTime,
    pub signature_fresh: bool,
    pub scanned_files: u64,
    pub skipped_files: u64,
    pub detected_files: u64,
    pub error_files: u64,
    pub findings: Vec<ClamAvFinding>,
    pub issues: Vec<ScanIssue>,
}

#[derive(Default)]
pub(super) struct ScanMetrics {
    pub(super) scanned_files: u64,
    pub(super) skipped_files: u64,
    pub(super) detected_files: u64,
    pub(super) error_files: u64,
    pub(super) findings: Vec<ClamAvFinding>,
    pub(super) issues: Vec<ScanIssue>,
}

#[derive(Debug, Clone)]
pub struct ClamAvScanner {
    executable: PathBuf,
    database: PathBuf,
    timeout: Duration,
}

impl ClamAvScanner {
    /// Creates a scanner for an absolute `ClamAV` executable and database path.
    ///
    /// # Errors
    /// Returns an error when a path is relative, missing, or the timeout is zero.
    pub fn new(
        executable: impl Into<PathBuf>,
        database: impl Into<PathBuf>,
        timeout: Duration,
    ) -> Result<Self, ClamAvError> {
        let executable = executable.into();
        let database = database.into();
        if !executable.is_absolute() || !executable.is_file() {
            return Err(ClamAvError::InvalidConfiguration(
                "ClamAV executable must be an existing absolute file path.",
            ));
        }
        if !database.is_absolute() || !database.is_dir() {
            return Err(ClamAvError::InvalidConfiguration(
                "ClamAV database must be an existing absolute directory path.",
            ));
        }
        if timeout.is_zero() {
            return Err(ClamAvError::InvalidConfiguration(
                "ClamAV scan timeout must be greater than zero.",
            ));
        }

        Ok(Self {
            executable,
            database,
            timeout,
        })
    }

    /// Returns the resolved `clamscan` executable path.
    #[must_use]
    pub fn executable(&self) -> &Path {
        &self.executable
    }

    /// Returns the resolved `ClamAV` signature database directory.
    #[must_use]
    pub fn database(&self) -> &Path {
        &self.database
    }

    /// Discovers an installed `ClamAV` binary and database directory from fixed protected locations.
    ///
    /// Returns `Ok(None)` when either `clamscan.exe` or a populated database directory is absent.
    ///
    /// # Errors
    /// Returns an error if configured paths exist in debug env overrides but are invalid.
    pub fn discover_installed(
        managed_db_dir: Option<&Path>,
        timeout: Duration,
    ) -> Result<Option<Self>, ClamAvError> {
        if let Some(env_scanner) = Self::from_environment()? {
            return Ok(Some(env_scanner));
        }

        let Some(executable) = discover_clamscan_executable() else {
            return Ok(None);
        };
        let Some(database) = discover_clamav_database(managed_db_dir) else {
            return Ok(None);
        };
        Self::new(executable, database, timeout).map(Some)
    }

    /// Reads paths supplied by a development launcher in debug builds.
    /// Release builds require a packaged, protected engine configuration.
    ///
    /// # Errors
    /// Returns an error when the configured paths are invalid.
    #[cfg(debug_assertions)]
    pub fn from_environment() -> Result<Option<Self>, ClamAvError> {
        let Some(executable) = env::var_os("SHIELDPLUS_CLAMAV_EXECUTABLE") else {
            return Ok(None);
        };
        let Some(database) = env::var_os("SHIELDPLUS_CLAMAV_DATABASE") else {
            return Ok(None);
        };
        Self::new(executable, database, Duration::from_mins(30)).map(Some)
    }

    /// Release builds do not execute environment-selected engine binaries.
    #[cfg(not(debug_assertions))]
    pub fn from_environment() -> Result<Option<Self>, ClamAvError> {
        Ok(None)
    }

    /// Reads the active `ClamAV` and signature database versions.
    ///
    /// # Errors
    /// Returns an error when `ClamAV` cannot run or its version output is invalid.
    pub fn probe(&self) -> Result<(ClamAvVersion, bool), ClamAvError> {
        let mut child = Command::new(&self.executable)
            .arg("--database")
            .arg(&self.database)
            .arg("--version")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("ClamAV version stdout pipe was not created."))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| io::Error::other("ClamAV version stderr pipe was not created."))?;
        let stdout_reader = thread::spawn(move || capture_bounded(stdout));
        let stderr_reader = thread::spawn(move || capture_bounded(stderr));
        let started = Instant::now();
        let status = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status,
                Ok(None) if started.elapsed() >= VERSION_PROBE_TIMEOUT => {
                    let _ = kill_and_reap(&mut child);
                    let _ = stdout_reader.join();
                    let _ = stderr_reader.join();
                    return Err(ClamAvError::VersionTimedOut);
                }
                Ok(None) => thread::sleep(Duration::from_millis(25)),
                Err(error) => {
                    let _ = kill_and_reap(&mut child);
                    let _ = stdout_reader.join();
                    let _ = stderr_reader.join();
                    return Err(ClamAvError::Io(error));
                }
            }
        };
        let output = stdout_reader.join().unwrap_or_default();
        let _diagnostics = stderr_reader.join().unwrap_or_default();
        if !status.success() {
            return Err(ClamAvError::VersionUnavailable);
        }
        let output = String::from_utf8_lossy(&output);
        let version = parse_clamav_version(&output).ok_or(ClamAvError::VersionUnrecognized)?;
        let fresh = is_signature_fresh(
            version.database_built_at,
            SystemTime::now(),
            MAX_SIGNATURE_AGE,
        );
        Ok((version, fresh))
    }

    /// Scans absolute file and directory targets and reports measured file results.
    ///
    /// # Errors
    /// Returns an error when the engine cannot be started or waited on.
    pub fn scan_paths(
        &self,
        targets: &[PathBuf],
        cancelled: &AtomicBool,
        mut on_progress: impl FnMut(ClamAvProgress),
    ) -> Result<ClamAvScanSummary, ClamAvError> {
        let (version, signature_fresh) = self.probe()?;
        let valid_targets: Vec<_> = targets
            .iter()
            .filter(|path| path.is_absolute() && (path.is_file() || path.is_dir()))
            .collect();
        let invalid_targets: Vec<_> = targets
            .iter()
            .filter(|path| !path.is_absolute() || (!path.is_file() && !path.is_dir()))
            .collect();
        let mut metrics = ScanMetrics {
            error_files: invalid_targets.len() as u64,
            ..ScanMetrics::default()
        };
        for path in invalid_targets {
            push_issue(
                &mut metrics.issues,
                ScanIssueKind::Error,
                Some(path.to_string_lossy().into_owned()),
                "Target is not an existing absolute file or directory.",
            );
        }

        if valid_targets.is_empty() {
            if targets.is_empty() {
                metrics.error_files = 1;
                push_issue(
                    &mut metrics.issues,
                    ScanIssueKind::Error,
                    None,
                    "No scan targets were configured.",
                );
            }
            return Ok(Self::summary(
                version,
                signature_fresh,
                ScanTermination::Completed,
                metrics,
            ));
        }

        let command = self.scan_command(&valid_targets);
        self.execute_command(
            command,
            version,
            signature_fresh,
            metrics,
            cancelled,
            &mut on_progress,
        )
    }

    /// Scans an explicit newline-delimited `--file-list` file in a single `ClamAV` invocation.
    ///
    /// # Errors
    /// Returns an error when `file_list` is not an existing file or `ClamAV` fails to start.
    pub fn scan_file_list(
        &self,
        file_list: &Path,
        cancelled: &AtomicBool,
        mut on_progress: impl FnMut(ClamAvProgress),
    ) -> Result<ClamAvScanSummary, ClamAvError> {
        if !file_list.is_absolute() || !file_list.is_file() {
            return Err(ClamAvError::InvalidConfiguration(
                "ClamAV file list must be an existing absolute file path.",
            ));
        }
        let (version, signature_fresh) = self.probe()?;
        let mut command = self.base_scan_command();
        command.arg("--file-list").arg(file_list);
        self.execute_command(
            command,
            version,
            signature_fresh,
            ScanMetrics::default(),
            cancelled,
            &mut on_progress,
        )
    }

    fn execute_command(
        &self,
        mut command: Command,
        version: ClamAvVersion,
        signature_fresh: bool,
        mut metrics: ScanMetrics,
        cancelled: &AtomicBool,
        on_progress: &mut impl FnMut(ClamAvProgress),
    ) -> Result<ClamAvScanSummary, ClamAvError> {
        let mut child = command.spawn()?;
        let (termination, exit_status, stderr_output) = run_scan_process(
            &mut child,
            self.timeout,
            cancelled,
            &mut metrics,
            on_progress,
        )?;

        if termination == ScanTermination::Completed && !expected_exit(exit_status, &metrics) {
            metrics.error_files += 1;
            let reason = if stderr_output.is_empty() {
                "ClamAV process exited unsuccessfully.".to_owned()
            } else {
                format!("ClamAV process exited unsuccessfully: {stderr_output}")
            };
            push_issue(&mut metrics.issues, ScanIssueKind::Error, None, &reason);
        }
        Ok(Self::summary(
            version,
            signature_fresh,
            termination,
            metrics,
        ))
    }

    fn base_scan_command(&self) -> Command {
        let mut command = Command::new(&self.executable);
        command
            .arg("--database")
            .arg(&self.database)
            .arg("--follow-dir-symlinks=0")
            .arg("--follow-file-symlinks=0")
            .arg("--verbose")
            .arg("--no-summary")
            .arg("--alert-exceeds-max")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    fn scan_command(&self, targets: &[&PathBuf]) -> Command {
        let mut command = self.base_scan_command();
        command.arg("--recursive").args(targets);
        command
    }

    fn summary(
        version: ClamAvVersion,
        signature_fresh: bool,
        termination: ScanTermination,
        metrics: ScanMetrics,
    ) -> ClamAvScanSummary {
        let outcome = if metrics.detected_files > 0 {
            EngineOutcome::Detected
        } else if termination != ScanTermination::Completed || metrics.error_files > 0 {
            EngineOutcome::Error
        } else if metrics.skipped_files > 0 {
            EngineOutcome::Partial
        } else if !signature_fresh {
            EngineOutcome::Stale
        } else {
            EngineOutcome::Clean
        };
        ClamAvScanSummary {
            outcome,
            termination,
            engine_version: version.engine_version,
            database_version: version.database_version,
            database_built_at: version.database_built_at,
            signature_fresh,
            scanned_files: metrics.scanned_files,
            skipped_files: metrics.skipped_files,
            detected_files: metrics.detected_files,
            error_files: metrics.error_files,
            findings: metrics.findings,
            issues: metrics.issues,
        }
    }
}

pub(crate) fn run_scan_process(
    child: &mut Child,
    timeout: Duration,
    cancelled: &AtomicBool,
    metrics: &mut ScanMetrics,
    on_progress: &mut impl FnMut(ClamAvProgress),
) -> Result<(ScanTermination, ExitStatus, String), ClamAvError> {
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| io::Error::other("ClamAV stdout pipe was not created."))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| io::Error::other("ClamAV stderr pipe was not created."))?;
    let (sender, receiver) = mpsc::sync_channel(64);
    let stdout_reader = thread::spawn(move || forward_lines(stdout, &sender));
    let stderr_reader = thread::spawn(move || capture_stderr(stderr));
    let started = Instant::now();
    let mut last_heartbeat = Instant::now();
    let mut termination = ScanTermination::Completed;
    let exit_status = loop {
        if consume_lines(&receiver, metrics, on_progress) {
            last_heartbeat = Instant::now();
        } else if last_heartbeat.elapsed() >= Duration::from_millis(500) {
            last_heartbeat = Instant::now();
            on_progress(ClamAvProgress {
                current_path: None,
                scanned_files: metrics.scanned_files,
                skipped_files: metrics.skipped_files,
                detected_files: metrics.detected_files,
                error_files: metrics.error_files,
            });
        }

        if cancelled.load(Ordering::Relaxed) {
            termination = ScanTermination::Cancelled;
            break kill_and_reap(child)?;
        }
        if started.elapsed() >= timeout {
            termination = ScanTermination::TimedOut;
            break kill_and_reap(child)?;
        }

        if let Some(status) = child.try_wait()? {
            break status;
        }
        thread::sleep(Duration::from_millis(25));
    };

    while let Ok(line) = receiver.recv_timeout(Duration::from_millis(20)) {
        consume_line(&line, metrics, on_progress);
    }
    let _ = stdout_reader.join();
    let stderr_output = stderr_reader.join().unwrap_or_default();
    Ok((termination, exit_status, stderr_output))
}

#[must_use]
pub fn parse_clamav_version(output: &str) -> Option<ClamAvVersion> {
    let line = output.lines().find(|line| line.starts_with("ClamAV "))?;
    let version_data = line.strip_prefix("ClamAV ")?;
    let mut parts = version_data.splitn(3, '/');
    let engine_version = parts.next()?.trim();
    let database_version = parts.next()?.trim().parse().ok()?;
    let database_built_at = parse_build_time(parts.next()?)?;
    if engine_version.is_empty() {
        return None;
    }
    Some(ClamAvVersion {
        engine_version: engine_version.to_owned(),
        database_version,
        database_built_at,
    })
}

#[must_use]
pub fn is_signature_fresh(built_at: SystemTime, now: SystemTime, max_age: Duration) -> bool {
    now.duration_since(built_at).is_ok_and(|age| age <= max_age)
}

#[must_use]
pub fn parse_scan_line(line: &str) -> ClamAvLine {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return ClamAvLine::Other;
    }
    if trimmed.starts_with("ERROR:") {
        return ClamAvLine::Error {
            path: None,
            reason: trimmed.to_owned(),
        };
    }
    if trimmed.starts_with("WARNING:") {
        return ClamAvLine::Skipped {
            path: None,
            reason: trimmed.to_owned(),
        };
    }
    let (path, result) = trimmed.rsplit_once(": ").unwrap_or(("", trimmed));
    let path = (!path.is_empty()).then(|| path.to_owned());
    if let Some(signature) = result.strip_suffix(" FOUND") {
        if signature == "Heuristics.Limits.Exceeded"
            || signature.starts_with("Heuristics.Limits.Exceeded.")
        {
            return ClamAvLine::Skipped {
                path,
                reason: signature.to_owned(),
            };
        }
        return path.map_or(ClamAvLine::Other, |path| ClamAvLine::Detection {
            path,
            signature: signature.to_owned(),
        });
    }
    if result == "OK" {
        return path.map_or(ClamAvLine::Other, ClamAvLine::Scanned);
    }
    if result.ends_with(" ERROR") || result.starts_with("ERROR:") {
        return ClamAvLine::Error {
            path,
            reason: result.to_owned(),
        };
    }
    if result.starts_with("WARNING:") {
        return ClamAvLine::Skipped {
            path,
            reason: result.to_owned(),
        };
    }
    ClamAvLine::Other
}

fn parse_build_time(input: &str) -> Option<SystemTime> {
    let fields: Vec<_> = input.split_whitespace().collect();
    if fields.len() != 5 {
        return None;
    }
    let month = match fields[1] {
        "Jan" => 1,
        "Feb" => 2,
        "Mar" => 3,
        "Apr" => 4,
        "May" => 5,
        "Jun" => 6,
        "Jul" => 7,
        "Aug" => 8,
        "Sep" => 9,
        "Oct" => 10,
        "Nov" => 11,
        "Dec" => 12,
        _ => return None,
    };
    let day = fields[2].parse::<u32>().ok()?;
    let time: Vec<_> = fields[3].split(':').collect();
    if time.len() != 3 {
        return None;
    }
    let hour = time[0].parse::<u64>().ok()?;
    let minute = time[1].parse::<u64>().ok()?;
    let second = time[2].parse::<u64>().ok()?;
    let year = fields[4].parse::<i64>().ok()?;
    let days_in_month = match month {
        2 if is_leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if day == 0 || day > days_in_month || hour > 23 || minute > 59 || second > 60 {
        return None;
    }
    let days = days_from_civil(year, month, i64::from(day));
    let time_of_day = i64::try_from((hour * 3_600) + (minute * 60) + second).ok()?;
    let seconds = days.checked_mul(86_400)?.checked_add(time_of_day)?;
    UNIX_EPOCH.checked_add(Duration::from_secs(u64::try_from(seconds).ok()?))
}

fn is_leap_year(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_from_civil(year: i64, month: u32, day: i64) -> i64 {
    let adjusted_year = year - i64::from(month <= 2);
    let era = adjusted_year.div_euclid(400);
    let year_of_era = adjusted_year - era * 400;
    let shifted_month = i64::from(month) + if month > 2 { -3 } else { 9 };
    let day_of_year = ((153 * shifted_month) + 2) / 5 + day - 1;
    let day_of_era = (year_of_era * 365) + (year_of_era / 4) - (year_of_era / 100) + day_of_year;
    (era * 146_097) + day_of_era - 719_468
}

fn forward_lines(stdout: impl Read, sender: &SyncSender<String>) {
    let mut reader = BufReader::new(stdout);
    let mut line = Vec::new();
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) => break,
            Ok(_) => {
                if sender
                    .send(String::from_utf8_lossy(&line).trim_end().to_owned())
                    .is_err()
                {
                    break;
                }
            }
            Err(_) => {
                let _ = sender.send("ERROR: unable to read ClamAV output".to_owned());
                break;
            }
        }
    }
}

fn capture_bounded(mut stream: impl Read) -> Vec<u8> {
    let mut buffer = [0_u8; 8_192];
    let mut captured = Vec::with_capacity(MAX_PROCESS_OUTPUT_BYTES);
    while let Ok(read) = stream.read(&mut buffer) {
        if read == 0 {
            break;
        }
        let remaining = MAX_PROCESS_OUTPUT_BYTES.saturating_sub(captured.len());
        captured.extend_from_slice(&buffer[..read.min(remaining)]);
    }
    captured
}

pub(super) fn capture_stderr(stream: impl Read) -> String {
    let bytes = capture_bounded(stream);
    let mut output = String::new();
    let mut previous_space = true;
    for (captured_chars, character) in String::from_utf8_lossy(&bytes).chars().enumerate() {
        if captured_chars >= MAX_DIAGNOSTIC_CHARS {
            break;
        }
        let character = if character.is_control() {
            ' '
        } else {
            character
        };
        if character.is_whitespace() {
            if !previous_space {
                output.push(' ');
                previous_space = true;
            }
        } else {
            output.push(character);
            previous_space = false;
        }
    }
    output.trim().to_owned()
}

fn consume_lines(
    receiver: &Receiver<String>,
    metrics: &mut ScanMetrics,
    on_progress: &mut impl FnMut(ClamAvProgress),
) -> bool {
    let mut any = false;
    while let Ok(line) = receiver.try_recv() {
        any = true;
        consume_line(&line, metrics, on_progress);
    }
    any
}

pub(super) fn consume_line(
    line: &str,
    metrics: &mut ScanMetrics,
    on_progress: &mut impl FnMut(ClamAvProgress),
) {
    let current_path = match parse_scan_line(line) {
        ClamAvLine::Scanned(path) => {
            metrics.scanned_files += 1;
            Some(path)
        }
        ClamAvLine::Detection { path, signature } => {
            metrics.scanned_files += 1;
            metrics.detected_files += 1;
            if metrics.findings.len() < MAX_SAVED_FINDINGS {
                metrics.findings.push(ClamAvFinding {
                    path: path.clone(),
                    signature,
                });
            }
            Some(path)
        }
        ClamAvLine::Skipped { path, reason } => {
            metrics.skipped_files += 1;
            push_issue(
                &mut metrics.issues,
                ScanIssueKind::Skipped,
                path.clone(),
                &reason,
            );
            path
        }
        ClamAvLine::Error { path, reason } => {
            metrics.error_files += 1;
            push_issue(
                &mut metrics.issues,
                ScanIssueKind::Error,
                path.clone(),
                &reason,
            );
            path
        }
        ClamAvLine::Other => None,
    };
    if current_path.is_some() {
        on_progress(ClamAvProgress {
            current_path,
            scanned_files: metrics.scanned_files,
            skipped_files: metrics.skipped_files,
            detected_files: metrics.detected_files,
            error_files: metrics.error_files,
        });
    }
}

fn push_issue(
    issues: &mut Vec<ScanIssue>,
    kind: ScanIssueKind,
    path: Option<String>,
    reason: &str,
) {
    if issues.len() < MAX_SAVED_ISSUES {
        issues.push(ScanIssue {
            kind,
            path,
            reason: reason.to_owned(),
        });
    }
}

fn expected_exit(status: ExitStatus, metrics: &ScanMetrics) -> bool {
    match status.code() {
        Some(0) => true,
        Some(1) => metrics.detected_files > 0 || metrics.skipped_files > 0,
        _ => false,
    }
}

fn kill_and_reap(child: &mut Child) -> io::Result<ExitStatus> {
    let _ = child.kill();
    child.wait()
}

/// Checks whether a directory contains compiled `ClamAV` definition files (`.cvd` or `.cld`).
#[must_use]
pub fn has_clamav_database_files(dir: &Path) -> bool {
    if !dir.is_dir() {
        return false;
    }
    ["main.cvd", "main.cld", "daily.cvd", "daily.cld"]
        .iter()
        .any(|file| dir.join(file).is_file())
}

/// Resolves the `freshclam.exe` executable from fixed protected locations and `PATH`.
#[must_use]
pub fn discover_freshclam_executable(clamscan_exe: Option<&Path>) -> Option<PathBuf> {
    if let Some(exe_dir) = clamscan_exe.and_then(Path::parent) {
        let sibling = exe_dir.join("freshclam.exe");
        if sibling.is_file() {
            return Some(sibling);
        }
    }
    let mut candidates = Vec::new();
    if let Ok(current_exe) = std::env::current_exe()
        && let Some(dir) = current_exe.parent()
    {
        candidates.push(dir.join("engines").join("clamav").join("freshclam.exe"));
        candidates.push(
            dir.join("resources")
                .join("engines")
                .join("clamav")
                .join("freshclam.exe"),
        );
    }
    if let Some(path_var) = env::var_os("PATH") {
        for dir in env::split_paths(&path_var) {
            candidates.push(dir.join("freshclam.exe"));
        }
    }
    candidates.push(PathBuf::from(r"C:\Program Files\ClamAV\freshclam.exe"));
    candidates.push(PathBuf::from(
        r"C:\Program Files (x86)\ClamAV\freshclam.exe",
    ));
    candidates.into_iter().find(|path| path.is_file())
}

/// Resolves the `clamscan.exe` executable from bundled, `PATH`, and standard install locations.
#[must_use]
pub fn discover_clamscan_executable() -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(current_exe) = std::env::current_exe()
        && let Some(dir) = current_exe.parent()
    {
        candidates.push(dir.join("engines").join("clamav").join("clamscan.exe"));
        candidates.push(
            dir.join("resources")
                .join("engines")
                .join("clamav")
                .join("clamscan.exe"),
        );
    }
    if let Some(path_var) = env::var_os("PATH") {
        for dir in env::split_paths(&path_var) {
            candidates.push(dir.join("clamscan.exe"));
        }
    }
    candidates.push(PathBuf::from(r"C:\Program Files\ClamAV\clamscan.exe"));
    candidates.push(PathBuf::from(r"C:\Program Files (x86)\ClamAV\clamscan.exe"));
    candidates.into_iter().find(|path| path.is_file())
}

/// Parses `DatabaseDirectory` from `freshclam.conf` or `clamd.conf` contents.
#[must_use]
pub fn parse_database_directory_from_conf(contents: &str) -> Option<PathBuf> {
    for raw_line in contents.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some(rest) = trimmed.strip_prefix("DatabaseDirectory") else {
            continue;
        };
        if !rest.starts_with(char::is_whitespace) {
            continue;
        }
        let val = rest.trim();
        let unquoted = val
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .or_else(|| val.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')))
            .unwrap_or(val)
            .trim();
        if !unquoted.is_empty() {
            return Some(PathBuf::from(unquoted));
        }
    }
    None
}

/// Reads just the installed `ClamAV` engine version from `clamscan.exe --version`,
/// even before any virus signature database is downloaded.
#[must_use]
pub fn probe_clamscan_engine_version(exe: &Path) -> Option<String> {
    let output = Command::new(exe)
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let combined = format!("{}\n{}", stdout, String::from_utf8_lossy(&output.stderr));
    if let Some(parsed) = parse_clamav_version(&combined) {
        return Some(parsed.engine_version);
    }
    for token in combined.split_whitespace() {
        if let Some(rest) = token.strip_prefix("ClamAV").or(Some(token)) {
            let trimmed = rest.trim_matches(|c: char| !c.is_ascii_digit() && c != '.');
            if trimmed.contains('.') && trimmed.chars().all(|c| c.is_ascii_digit() || c == '.') {
                return Some(trimmed.to_owned());
            }
        }
    }
    None
}

fn discover_clamav_database(managed_db_dir: Option<&Path>) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(managed) = managed_db_dir {
        candidates.push(managed.to_path_buf());
    }
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        candidates.push(
            PathBuf::from(local)
                .join("ShieldPlus")
                .join("definitions")
                .join("clamav"),
        );
    }
    candidates.push(PathBuf::from(
        r"C:\ProgramData\ShieldPlus\definitions\clamav",
    ));
    candidates.push(PathBuf::from(r"C:\ProgramData\ClamAV"));
    candidates.push(PathBuf::from(r"C:\Program Files\ClamAV\database"));
    if let Ok(current_exe) = std::env::current_exe()
        && let Some(dir) = current_exe.parent()
    {
        candidates.push(dir.join("engines").join("clamav").join("database"));
    }

    let mut conf_dirs = Vec::new();
    if let Some(exe) =
        discover_clamscan_executable().or_else(|| discover_freshclam_executable(None))
        && let Some(dir) = exe.parent()
    {
        conf_dirs.push(dir.to_path_buf());
        if let Some(parent) = dir.parent() {
            conf_dirs.push(parent.to_path_buf());
        }
    }
    if let Some(path_var) = env::var_os("PATH") {
        for dir in env::split_paths(&path_var) {
            conf_dirs.push(dir.clone());
            if let Some(parent) = dir.parent() {
                conf_dirs.push(parent.to_path_buf());
            }
        }
    }
    for dir in conf_dirs {
        for name in ["freshclam.conf", "clamd.conf"] {
            let conf_path = dir.join(name);
            if conf_path.is_file()
                && let Ok(text) = std::fs::read_to_string(&conf_path)
                && let Some(db_dir) = parse_database_directory_from_conf(&text)
            {
                candidates.push(db_dir);
            }
        }
    }

    candidates
        .into_iter()
        .find(|dir| has_clamav_database_files(dir))
}

#[cfg(test)]
mod exit_tests {
    use super::{ScanMetrics, expected_exit};
    use std::process::ExitStatus;

    #[cfg(unix)]
    fn detection_exit() -> ExitStatus {
        use std::os::unix::process::ExitStatusExt;
        ExitStatus::from_raw(1 << 8)
    }

    #[cfg(windows)]
    fn detection_exit() -> ExitStatus {
        use std::os::windows::process::ExitStatusExt;
        ExitStatus::from_raw(1)
    }

    #[test]
    fn detection_exit_without_a_recognized_finding_is_not_successful() {
        assert!(!expected_exit(detection_exit(), &ScanMetrics::default()));
    }

    #[test]
    fn detection_exit_with_a_recognized_detection_or_limit_is_expected() {
        assert!(expected_exit(
            detection_exit(),
            &ScanMetrics {
                detected_files: 1,
                ..ScanMetrics::default()
            }
        ));
        assert!(expected_exit(
            detection_exit(),
            &ScanMetrics {
                skipped_files: 1,
                ..ScanMetrics::default()
            }
        ));
    }
}
