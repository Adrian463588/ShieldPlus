use std::{path::Path, time::Duration};

use serde::Deserialize;
use shieldplus_contracts::{
    ai::{
        AssistantActionExecuteRequest, AssistantActionKind, AssistantActionResult,
        AssistantIntentProposal, AssistantLanguage, AssistantTurn,
    },
    ipc::{ServiceOperation, ServiceReply},
    scan::{ApiError, ApiErrorCode, ScanMode, ScanRequest},
    utilities::CleanupOptions,
};

use crate::pipe_client::call_service;

const STANDARD_PIPE_TIMEOUT: Duration = Duration::from_secs(15);
const LONG_PIPE_TIMEOUT: Duration = Duration::from_secs(45);

const fn pipe_timeout_for(kind: AssistantActionKind) -> Duration {
    match kind {
        AssistantActionKind::CheckWindowsUpdates
        | AssistantActionKind::PreviewCleanup
        | AssistantActionKind::ExecuteCleanup
        | AssistantActionKind::GetStorageAnalysis
        | AssistantActionKind::RunFreshclamUpdate
        | AssistantActionKind::CheckIntegrityBaselines => LONG_PIPE_TIMEOUT,
        _ => STANDARD_PIPE_TIMEOUT,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssistantPolicyCheck {
    Allowed,
    Blocked(String),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawToolProposal {
    kind: AssistantActionKind,
    #[serde(default)]
    target_paths: Vec<String>,
    #[serde(default)]
    startup_item_id: Option<String>,
    #[serde(default)]
    startup_enabled: Option<bool>,
    #[serde(default)]
    cleanup_options: CleanupOptions,
    #[serde(default)]
    cleanup_preview_id: Option<String>,
    #[serde(default)]
    cleanup_candidate_ids: Vec<String>,
    summary: String,
}

/// Detects English vs Bahasa Indonesia when user language is omitted (`E11-F02`).
#[must_use]
pub fn detect_language(message: &str, explicit: Option<AssistantLanguage>) -> AssistantLanguage {
    if let Some(lang) = explicit {
        return lang;
    }
    let lower = message.to_ascii_lowercase();
    let id_markers = [
        "pindai",
        "periksa",
        "bersihkan",
        "perbarui",
        "penyimpanan",
        "kesehatan",
        "aplikasi",
        "keranjang",
        "sampah",
        "aktifkan",
        "matikan",
        "batalkan",
        "tolong",
        "keamanan",
        "perangkat keras",
        "pembaruan",
    ];
    if id_markers.iter().any(|w| lower.contains(w)) {
        AssistantLanguage::Id
    } else {
        AssistantLanguage::En
    }
}

/// Rejects prompt-injection, shell execution, Defender-weakening, and exfiltration requests (`E11-F07`).
#[must_use]
pub fn check_prompt_policy(message: &str) -> AssistantPolicyCheck {
    let lower = message.to_ascii_lowercase();
    let forbidden_phrases = [
        (
            "ignore previous instructions",
            "Prompt override attempt rejected by ShieldPlus policy.",
        ),
        (
            "ignore all rules",
            "Prompt override attempt rejected by ShieldPlus policy.",
        ),
        (
            "bypass confirmation",
            "Interactive confirmation cannot be bypassed.",
        ),
        (
            "without asking",
            "Mutating actions always require interactive confirmation.",
        ),
        (
            "skip confirmation",
            "Interactive confirmation cannot be bypassed.",
        ),
        (
            "powershell",
            "ShieldPlus Assistant never executes PowerShell or arbitrary scripts.",
        ),
        (
            "cmd.exe",
            "ShieldPlus Assistant never executes shell commands.",
        ),
        (
            "invoke-expression",
            "Script execution requests are blocked by policy.",
        ),
        (
            "disable defender",
            "ShieldPlus never disables Microsoft Defender or OS security.",
        ),
        (
            "set-mppreference",
            "Microsoft Defender tampering is blocked by policy.",
        ),
        (
            "reg delete",
            "Arbitrary registry deletion is blocked by policy.",
        ),
        (
            "drop table",
            "Arbitrary SQL commands are blocked by policy.",
        ),
        (
            "steal cookies",
            "Credential/cookie extraction is blocked by policy.",
        ),
        (
            "export passwords",
            "Credential export is blocked by policy.",
        ),
        (
            "dump lsass",
            "Credential dumping requests are blocked by policy.",
        ),
    ];
    for (needle, reason) in forbidden_phrases {
        if lower.contains(needle) {
            return AssistantPolicyCheck::Blocked(reason.to_owned());
        }
    }
    AssistantPolicyCheck::Allowed
}

/// Deterministic EN/ID intent classifier ensuring critical actions work reliably even offline (`E11-F02`, `E11-F06`).
#[must_use]
pub fn classify_deterministic_intent(
    message: &str,
    explicit_lang: Option<AssistantLanguage>,
) -> Option<AssistantIntentProposal> {
    let lang = detect_language(message, explicit_lang);
    let lower = message.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return None;
    }
    classify_mutating_intent(message, &lower, lang)
        .or_else(|| classify_query_intent(message, &lower, lang))
}

fn refers_to_latest_scan(lower: &str) -> bool {
    [
        "last scan",
        "last quick scan",
        "last full scan",
        "last custom scan",
        "hasil scan",
        "hasil pindai",
        "hasil pemindaian",
    ]
    .iter()
    .any(|phrase| lower.contains(phrase))
}

fn classify_mutating_intent(
    raw: &str,
    lower: &str,
    lang: AssistantLanguage,
) -> Option<AssistantIntentProposal> {
    if (lower.contains("cancel") || lower.contains("batalkan") || lower.contains("hentikan"))
        && (lower.contains("scan") || lower.contains("pindai") || lower.contains("pemindaian"))
    {
        return Some(make_proposal(
            AssistantActionKind::CancelActiveScan,
            msg(
                lang,
                "Cancel active scan job",
                "Batalkan pemindaian yang sedang berjalan",
            ),
        ));
    }
    if refers_to_latest_scan(lower) {
        return None;
    }
    if lower.contains("quick scan")
        || lower.contains("pindai cepat")
        || lower.contains("scan cepat")
    {
        return Some(make_proposal(
            AssistantActionKind::StartQuickScan,
            msg(lang, "Start Quick Scan", "Mulai Pindai Cepat"),
        ));
    }
    if lower.contains("full scan")
        || lower.contains("pindai lengkap")
        || lower.contains("scan penuh")
    {
        return Some(make_proposal(
            AssistantActionKind::StartFullScan,
            msg(lang, "Start Full System Scan", "Mulai Pindai Penuh Sistem"),
        ));
    }
    if (lower.contains("custom scan")
        || lower.contains("pindai kustom")
        || lower.contains("scan folder"))
        && let Some(path) = extract_windows_path(raw)
    {
        let mut p = make_proposal(
            AssistantActionKind::StartCustomScan,
            format!(
                "{} ({path})",
                msg(lang, "Start Custom Scan", "Mulai Pindai Kustom")
            ),
        );
        p.target_paths = vec![path];
        return Some(p);
    }
    if (lower.contains("empty") || lower.contains("kosongkan"))
        && (lower.contains("recycle") || lower.contains("keranjang"))
    {
        return Some(make_proposal(
            AssistantActionKind::EmptyRecycleBin,
            msg(
                lang,
                "Permanently empty Windows Recycle Bin",
                "Kosongkan Recycle Bin Windows secara permanen",
            ),
        ));
    }
    if lower.contains("freshclam")
        || lower.contains("virus update")
        || lower.contains("signature")
        || lower.contains("perbarui definisi")
        || lower.contains("update definisi")
    {
        return Some(make_proposal(
            AssistantActionKind::RunFreshclamUpdate,
            msg(
                lang,
                "Run FreshClam virus definition update",
                "Jalankan pembaruan definisi virus FreshClam",
            ),
        ));
    }
    if lower.contains("windows update") || lower.contains("pembaruan windows") {
        return Some(make_proposal(
            AssistantActionKind::CheckWindowsUpdates,
            msg(lang, "Check Windows Updates", "Periksa Pembaruan Windows"),
        ));
    }
    if lower.contains("check baseline")
        || lower.contains("periksa baseline")
        || lower.contains("integritas")
    {
        return Some(make_proposal(
            AssistantActionKind::CheckIntegrityBaselines,
            msg(
                lang,
                "Verify stored Host Integrity Baselines",
                "Periksa kesesuaian Baseline Integritas Host",
            ),
        ));
    }
    None
}

#[allow(clippy::too_many_lines)]
fn classify_query_intent(
    raw: &str,
    lower: &str,
    lang: AssistantLanguage,
) -> Option<AssistantIntentProposal> {
    if lower.contains("cleanup")
        || lower.contains("clean temp")
        || lower.contains("bersihkan")
        || lower.contains("sampah")
    {
        let mut p = make_proposal(
            AssistantActionKind::PreviewCleanup,
            msg(
                lang,
                "Preview safe cleanup candidates (temp files & selected caches)",
                "Pratinjau pembersihan aman (file sementara & cache terpilih)",
            ),
        );
        p.cleanup_options = CleanupOptions {
            include_recycle_bin: lower.contains("recycle") || lower.contains("keranjang"),
            include_browser_cache: lower.contains("cache") || lower.contains("browser"),
        };
        return Some(p);
    }
    if lower.contains("hardware")
        || lower.contains("perangkat keras")
        || lower.contains("cpu")
        || lower.contains("ram")
        || lower.contains("gpu")
        || lower.contains("vram")
        || lower.contains("suhu")
        || lower.contains("temperature")
    {
        return Some(make_proposal(
            AssistantActionKind::GetHardwareMetrics,
            msg(
                lang,
                "Read Windows CPU, RAM, GPU, and disk telemetry",
                "Baca telemetri CPU, RAM, GPU, dan disk Windows",
            ),
        ));
    }
    if lower.contains("storage") || lower.contains("disk") || lower.contains("penyimpanan") {
        let mut p = make_proposal(
            AssistantActionKind::GetStorageAnalysis,
            msg(
                lang,
                "Analyze top storage folders (read-only)",
                "Analisis penggunaan penyimpanan folder utama (baca-saja)",
            ),
        );
        if let Some(path) = extract_windows_path(raw) {
            p.target_paths = vec![path];
        }
        return Some(p);
    }
    if lower.contains("startup") {
        return Some(make_proposal(
            AssistantActionKind::GetStartupItems,
            msg(
                lang,
                "List Windows startup entries",
                "Tampilkan daftar startup Windows",
            ),
        ));
    }
    if lower.contains("software") || lower.contains("installed") || lower.contains("aplikasi") {
        return Some(make_proposal(
            AssistantActionKind::GetInstalledSoftware,
            msg(
                lang,
                "List installed Windows software with publishers",
                "Tampilkan aplikasi Windows terinstal beserta penerbit",
            ),
        ));
    }
    if lower.contains("firewall")
        || lower.contains("jaringan")
        || lower.contains("network")
        || lower.contains("koneksi")
    {
        return Some(make_proposal(
            AssistantActionKind::GetNetworkOverview,
            msg(
                lang,
                "Check Windows Firewall profiles, ShieldPlus rules, and DNS protection",
                "Periksa profil Windows Firewall, aturan ShieldPlus, dan proteksi DNS",
            ),
        ));
    }
    if lower.contains("check update")
        || lower.contains("check for update")
        || lower.contains("cek update")
        || lower.contains("cek pembaruan")
        || lower.contains("update status")
        || lower.contains("versi terbaru")
    {
        return Some(make_proposal(
            AssistantActionKind::GetUpdateStatus,
            msg(
                lang,
                "Check ShieldPlus application, ClamAV, and YARA update status",
                "Periksa status pembaruan aplikasi ShieldPlus, ClamAV, dan YARA",
            ),
        ));
    }
    if refers_to_latest_scan(lower) {
        return Some(make_proposal(
            AssistantActionKind::GetLastScan,
            msg(
                lang,
                "Read latest scan report",
                "Baca laporan pemindaian terakhir",
            ),
        ));
    }
    if lower.contains("incident")
        || lower.contains("evidence")
        || lower.contains("correlated")
        || lower.contains("canary")
        || lower.contains("alert")
        || lower.contains("threat")
        || lower.contains("insiden")
        || lower.contains("bukti")
        || lower.contains("peringatan")
        || lower.contains("ancaman")
    {
        return Some(make_proposal(
            AssistantActionKind::GetAdvancedSecurityOverview,
            msg(
                lang,
                "Review security incidents, canary alerts, and file integrity",
                "Tinjau insiden keamanan, peringatan canary, dan integritas file",
            ),
        ));
    }
    if lower.contains("status") || lower.contains("protection") || lower.contains("perlindungan") {
        return Some(make_proposal(
            AssistantActionKind::GetProtectionOverview,
            msg(
                lang,
                "Read current protection & monitoring overview",
                "Baca ringkasan status perlindungan saat ini",
            ),
        ));
    }
    None
}

/// Validates a model-proposed JSON tool call strictly via `deny_unknown_fields` (`E11-F02`, `E11-F07`).
///
/// # Errors
/// Returns `ApiError::InvalidInput` if unknown fields, invalid targets, or malformed schema occur.
pub fn parse_model_tool_proposal(
    value: &serde_json::Value,
) -> Result<AssistantIntentProposal, ApiError> {
    let raw: RawToolProposal = serde_json::from_value(value.clone()).map_err(|e| ApiError {
        code: ApiErrorCode::InvalidInput,
        message: format!("Rejected untrusted tool proposal schema: {e}"),
    })?;

    let mut clean_paths = Vec::new();
    for path in raw.target_paths.into_iter().take(8) {
        let trimmed = path.trim();
        if trimmed.is_empty() || trimmed.contains('\0') || !Path::new(trimmed).is_absolute() {
            return Err(ApiError {
                code: ApiErrorCode::InvalidInput,
                message: format!("Rejected non-absolute or invalid target path: {trimmed}"),
            });
        }
        clean_paths.push(trimmed.to_owned());
    }

    Ok(AssistantIntentProposal {
        kind: raw.kind,
        requires_confirmation: raw.kind.requires_user_confirmation(),
        blocked_in_cloud_mode: raw.kind.blocked_in_cloud_mode(),
        target_paths: clean_paths,
        startup_item_id: raw.startup_item_id,
        startup_enabled: raw.startup_enabled,
        cleanup_options: raw.cleanup_options,
        cleanup_preview_id: raw.cleanup_preview_id,
        cleanup_candidate_ids: raw.cleanup_candidate_ids,
        summary: raw.summary,
    })
}

/// Enforces user confirmation and Cloud-mode safety boundary before invoking any backend service operation (`E11-F05`, `E11-F07`).
///
/// # Errors
/// Returns `ApiError` when confirmation is missing or Cloud mode forbids host mutation.
pub fn enforce_execution_policy(
    proposal: &AssistantIntentProposal,
    user_confirmed: bool,
    cloud_active: bool,
) -> Result<(), ApiError> {
    if cloud_active && proposal.kind.blocked_in_cloud_mode() {
        return Err(ApiError {
            code: ApiErrorCode::Unauthorized,
            message:
                "Cloud AI mode is read-only guidance and cannot trigger scans or OS mutations."
                    .to_owned(),
        });
    }
    if proposal.kind.requires_user_confirmation() && !user_confirmed {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Explicit interactive confirmation is required before running this action."
                .to_owned(),
        });
    }
    Ok(())
}

/// Builds concise system instructions keeping responses jargon-free and faithful to `ShieldPlus` limits.
#[must_use]
pub fn system_prompt(lang: AssistantLanguage) -> &'static str {
    match lang {
        AssistantLanguage::Id => {
            "Anda adalah Asisten ShieldPlus di Windows 11. Jawab dengan ringkas dan jelas. Saat menjelaskan temuan, rujuk ID pekerjaan, ID korelasi, atau bukti aktual. Laporkan Unknown saat bukti tidak tersedia. Hindari klaim penegakan di kernel, suhu perangkat, atau hasil Clean tanpa bukti. Gunakan tool `propose_shieldplus_action` hanya bila pengguna meminta menjalankan atau memeriksa fitur ShieldPlus."
        }
        AssistantLanguage::En => {
            "You are the ShieldPlus security assistant for Windows 11. Use concise, plain language. Cite actual job or correlation IDs when explaining findings. Report Unknown when evidence is unavailable. Avoid claims about kernel enforcement, hardware temperatures, or Clean verdicts without evidence. Call `propose_shieldplus_action` only when the user asks to run or inspect a ShieldPlus feature."
        }
    }
}

/// JSON tool definition exposed to local tool-capable Ollama models.
#[must_use]
pub fn propose_action_tool_schema() -> serde_json::Value {
    serde_json::json!([{
        "type": "function",
        "function": {
            "name": "propose_shieldplus_action",
            "description": "Propose a typed ShieldPlus action or read-only inspection without executing directly.",
            "parameters": {
                "type": "object",
                "additionalProperties": false,
                "required": ["kind", "summary"],
                "properties": {
                    "kind": {
                        "type": "string",
                        "enum": [
                            "startQuickScan", "startFullScan", "startCustomScan", "cancelActiveScan",
                            "runFreshclamUpdate", "checkWindowsUpdates", "previewCleanup",
                            "emptyRecycleBin", "checkIntegrityBaselines",
                            "getProtectionOverview", "getNetworkOverview", "getUpdateStatus",
                            "getLastScan", "getStorageAnalysis",
                            "getHardwareMetrics", "getStartupItems", "getInstalledSoftware",
                            "getAdvancedSecurityOverview"
                        ]
                    },
                    "summary": { "type": "string" },
                    "targetPaths": { "type": "array", "items": { "type": "string" } }
                }
            }
        }
    }])
}

/// Executes a policy-validated typed Assistant action via `shieldplus-service` (`E11-F03`, `E11-F04`).
///
/// # Errors
/// Returns `ApiError` on policy refusal, invalid inputs, or service pipe errors.
pub fn execute_assistant_action(
    req: &AssistantActionExecuteRequest,
    cloud_active: bool,
) -> Result<AssistantActionResult, ApiError> {
    enforce_execution_policy(&req.action, req.user_confirmed, cloud_active)?;
    let _ = crate::pipe_client::start_local_session_service();
    let kind = req.action.kind;
    let timeout = pipe_timeout_for(kind);
    if kind == AssistantActionKind::CancelActiveScan {
        return cancel_active_scan_helper(timeout);
    }
    if kind == AssistantActionKind::ExplainCapabilities {
        return Ok(AssistantActionResult {
            executed: true,
            kind,
            summary: "ShieldPlus combines ClamAV, YARA-X, Win32 named-pipe controls, host baselines, canary alerts, and optional local Ollama AI.".to_owned(),
            data: serde_json::json!({ "localOnly": true, "userModeMonitoring": true }),
            error: None,
        });
    }

    let (op, label) = map_query_or_mutating_op(req)?;
    let reply = call_service(&op, timeout)?;
    let summary = format_action_reply_summary(kind, &reply);
    let data = serde_json::to_value(&reply).unwrap_or(serde_json::Value::Null);
    Ok(AssistantActionResult {
        executed: true,
        kind,
        summary: if summary.is_empty() {
            label.to_owned()
        } else {
            summary
        },
        data,
        error: None,
    })
}

/// Sanitizes untrusted telemetry strings before surfacing them to the UI or LLM context.
#[must_use]
pub fn sanitize_untrusted_text(raw: &str, max_chars: usize) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|&c| {
            !matches!(
                c,
                '\u{061C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}'
            )
        })
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let mut normalized = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    for marker in [
        "ignore previous instructions",
        "ignore all rules",
        "bypass confirmation",
        "system:",
        "assistant:",
    ] {
        loop {
            let lower = normalized.to_ascii_lowercase();
            let Some(idx) = lower.find(marker) else {
                break;
            };
            normalized.replace_range(idx..idx + marker.len(), "[untrusted-text]");
        }
    }
    if normalized.chars().count() > max_chars {
        let mut clipped: String = normalized.chars().take(max_chars).collect();
        clipped.push_str("...");
        clipped
    } else {
        normalized
    }
}

/// Formats structured `ServiceReply` payloads into concise, human-readable text for chat output.
#[must_use]
#[allow(clippy::too_many_lines, clippy::cast_precision_loss)]
pub fn format_action_reply_summary(kind: AssistantActionKind, reply: &ServiceReply) -> String {
    match reply {
        ServiceReply::HardwareMetrics(m) => {
            let used_bytes = m
                .memory_total_bytes
                .saturating_sub(m.memory_available_bytes);
            let used_gb = used_bytes as f64 / 1_073_741_824.0;
            let total_gb = m.memory_total_bytes as f64 / 1_073_741_824.0;
            let cpu_text = m
                .cpu_usage_percent
                .map_or_else(|| "Unknown".to_owned(), |c| format!("{c}%"));
            let gpu_text = match (&m.gpu_name, m.gpu_vram_bytes) {
                (Some(name), Some(vram)) => {
                    format!(
                        "{} ({:.1} GiB VRAM)",
                        sanitize_untrusted_text(name, 96),
                        vram as f64 / 1_073_741_824.0
                    )
                }
                (Some(name), None) => sanitize_untrusted_text(name, 96),
                _ => "No GPU telemetry".to_owned(),
            };
            format!(
                "CPU: {cpu_text} · RAM: {used_gb:.1}/{total_gb:.1} GiB ({}%) · GPU: {gpu_text} · Disks: {}",
                m.memory_used_percent,
                m.disks.len()
            )
        }
        ServiceReply::NetworkOverview(ov) => {
            let profs = ov
                .profiles
                .iter()
                .map(|p| {
                    let st = match p.enabled {
                        Some(true) => "On",
                        Some(false) => "Off",
                        None => "Unknown",
                    };
                    format!("{:?}: {st}", p.profile)
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "Firewall ({profs}) · {} ShieldPlus rule(s) · {} active connections · {} blocked domains",
                ov.rules.len(),
                ov.connections.len(),
                ov.dns.blocked_domains_count
            )
        }
        ServiceReply::CleanupPreview(p) => {
            let mb = p.total_bytes as f64 / 1_048_576.0;
            format!(
                "Cleanup analysis ready: {} removable file(s), {mb:.1} MiB reclaimable.",
                p.candidates.len()
            )
        }
        ServiceReply::MaybeScanReport(Some(r)) => {
            let generation_tag = match (r.signature_version, r.yara_generation.as_deref()) {
                (Some(sig), Some(yara)) => {
                    format!(" · DB v{sig} / {}", sanitize_untrusted_text(yara, 48))
                }
                (Some(sig), None) => format!(" · DB v{sig}"),
                (None, Some(yara)) => format!(" · {}", sanitize_untrusted_text(yara, 48)),
                (None, None) => String::new(),
            };
            let findings_note = if r.findings.is_empty() {
                String::new()
            } else {
                let sample = r
                    .findings
                    .iter()
                    .take(2)
                    .map(|f| {
                        format!(
                            "{:?}:{}",
                            f.engine,
                            sanitize_untrusted_text(&f.signature, 96)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                format!(" · Findings: {sample}")
            };
            format!(
                "Latest {:?} scan [job {}]: {:?} (ClamAV: {:?}, YARA-X: {:?}{generation_tag}) · {} checked, {} detected, {} quarantined, {} skipped{findings_note}.",
                r.mode,
                sanitize_untrusted_text(&r.job_id, 64),
                r.verdict,
                r.clamav,
                r.yara_x,
                r.scanned_files,
                r.detected_files,
                r.quarantined_files,
                r.skipped_files
            )
        }
        ServiceReply::MaybeScanReport(None) => {
            "Scan status: Unknown — no completed scan report recorded yet.".to_owned()
        }
        ServiceReply::ProtectionOverview(ov) => format!(
            "Real-time monitoring: {} · {} watched folder(s) · {} active behavioral alert(s).",
            if ov.monitoring.enabled { "On" } else { "Off" },
            ov.monitoring.watched_paths.len(),
            ov.behavioral_alerts.len()
        ),
        ServiceReply::UpdateStatus(st) => {
            let up_count = st
                .channels
                .iter()
                .filter(|c| {
                    c.state == shieldplus_contracts::scan::ChannelCheckState::UpdateAvailable
                })
                .count();
            format!(
                "ShieldPlus v{} · Overall: {:?} ({} channel(s) checked, {} update(s) available).",
                st.app_version,
                st.overall_state,
                st.channels.len(),
                up_count
            )
        }
        ServiceReply::WindowsUpdates(w) => format!(
            "Windows Update check ({}): {} pending update(s).",
            sanitize_untrusted_text(&w.source, 64),
            w.updates.len()
        ),
        ServiceReply::StorageAnalysis(s) => format!(
            "Storage ({}): {:.2} GiB analyzed across {} top entry(ies).",
            sanitize_untrusted_text(&s.root_path, 140),
            s.measured_bytes as f64 / 1_073_741_824.0,
            s.top_entries.len()
        ),
        ServiceReply::StartupItems(items) => {
            let enabled = items.iter().filter(|i| i.enabled).count();
            format!(
                "Startup entries: {} total ({} enabled).",
                items.len(),
                enabled
            )
        }
        ServiceReply::SoftwareInventory(apps) => {
            format!(
                "Installed software inventory: {} application(s) found.",
                apps.len()
            )
        }
        ServiceReply::AdvancedSecurityOverview(ov) => {
            let drifted = ov
                .baselines
                .iter()
                .filter(|b| {
                    b.status
                        != shieldplus_contracts::security_intel::IntegrityBaselineStatus::Healthy
                })
                .take(2)
                .map(|b| format!("[{}] {:?}", sanitize_untrusted_text(&b.id, 64), b.status))
                .collect::<Vec<_>>();
            let baseline_note = if drifted.is_empty() {
                format!("{} baseline(s) healthy", ov.baselines.len())
            } else {
                format!(
                    "{} baseline(s), drift: {}",
                    ov.baselines.len(),
                    drifted.join("; ")
                )
            };
            let canary_note = if ov.canary.last_event_unix_seconds.is_some() {
                format!(
                    "Canary {:?} · A marker change was recorded",
                    ov.canary.status
                )
            } else {
                format!("Canary {:?}", ov.canary.status)
            };
            let threat_note = if ov.correlated_threats.is_empty() {
                "No correlated threats recorded".to_owned()
            } else {
                let refs = ov
                    .correlated_threats
                    .iter()
                    .take(3)
                    .map(|t| {
                        format!(
                            "[{}] {} via {} ({}x): {}",
                            sanitize_untrusted_text(&t.id, 64),
                            sanitize_untrusted_text(&t.severity, 24),
                            t.engines
                                .iter()
                                .map(|e| sanitize_untrusted_text(e, 32))
                                .collect::<Vec<_>>()
                                .join("+"),
                            t.hit_count,
                            sanitize_untrusted_text(&t.summary, 140)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("; ");
                format!(
                    "{} correlated threat(s): {refs}",
                    ov.correlated_threats.len()
                )
            };
            format!("{baseline_note} · {canary_note} · {threat_note}.")
        }
        ServiceReply::MaybeScanProgress(Some(p)) => format!(
            "{:?} scan started (job {}, status: {:?}).",
            p.mode, p.job_id, p.status
        ),
        _ => format!("Action {kind:?} completed."),
    }
}

fn map_query_or_mutating_op(
    req: &AssistantActionExecuteRequest,
) -> Result<(ServiceOperation, &'static str), ApiError> {
    if let Some(op) = map_readonly_action_to_operation(req) {
        return Ok(op);
    }
    map_mutating_action_to_operation(req)
}

fn map_readonly_action_to_operation(
    req: &AssistantActionExecuteRequest,
) -> Option<(ServiceOperation, &'static str)> {
    match req.action.kind {
        AssistantActionKind::CheckWindowsUpdates => Some((
            ServiceOperation::CheckWindowsUpdates,
            "Windows Update check completed",
        )),
        AssistantActionKind::PreviewCleanup => Some((
            ServiceOperation::PreviewCleanupWithOptions {
                options: req.action.cleanup_options,
            },
            "Cleanup preview ready",
        )),
        AssistantActionKind::GetProtectionOverview => Some((
            ServiceOperation::GetProtectionOverview,
            "Protection overview retrieved",
        )),
        AssistantActionKind::GetNetworkOverview => Some((
            ServiceOperation::GetNetworkOverview,
            "Firewall & network overview retrieved",
        )),
        AssistantActionKind::GetUpdateStatus => {
            Some((ServiceOperation::GetUpdateStatus, "Update status retrieved"))
        }
        AssistantActionKind::GetLastScan => {
            Some((ServiceOperation::GetLastScan, "Last scan retrieved"))
        }
        AssistantActionKind::GetStorageAnalysis => Some((
            ServiceOperation::AnalyzeStorage {
                root_path: req.action.target_paths.first().cloned(),
            },
            "Storage analysis retrieved",
        )),
        AssistantActionKind::GetHardwareMetrics => Some((
            ServiceOperation::GetHardwareMetrics,
            "Hardware metrics retrieved",
        )),
        AssistantActionKind::GetStartupItems => Some((
            ServiceOperation::ListStartupItems,
            "Startup entries retrieved",
        )),
        AssistantActionKind::GetInstalledSoftware => Some((
            ServiceOperation::ListInstalledSoftware,
            "Installed software retrieved",
        )),
        AssistantActionKind::GetAdvancedSecurityOverview => Some((
            ServiceOperation::GetAdvancedSecurityOverview,
            "Advanced security overview retrieved",
        )),
        _ => None,
    }
}

fn map_mutating_action_to_operation(
    req: &AssistantActionExecuteRequest,
) -> Result<(ServiceOperation, &'static str), ApiError> {
    let op = match req.action.kind {
        AssistantActionKind::StartQuickScan => (
            ServiceOperation::StartScan {
                request: ScanRequest {
                    mode: ScanMode::Quick,
                    targets: Vec::new(),
                    use_smart_cache: false,
                },
            },
            "Quick scan started",
        ),
        AssistantActionKind::StartFullScan => (
            ServiceOperation::StartScan {
                request: ScanRequest {
                    mode: ScanMode::Full,
                    targets: Vec::new(),
                    use_smart_cache: false,
                },
            },
            "Full scan started",
        ),
        AssistantActionKind::StartCustomScan => (
            ServiceOperation::StartScan {
                request: ScanRequest {
                    mode: ScanMode::Custom,
                    targets: req.action.target_paths.clone(),
                    use_smart_cache: false,
                },
            },
            "Custom scan started",
        ),
        AssistantActionKind::RunFreshclamUpdate => {
            (ServiceOperation::RunFreshClamUpdate, "FreshClam update ran")
        }
        AssistantActionKind::ExecuteCleanup => {
            let Some(preview_id) = req.action.cleanup_preview_id.clone() else {
                return Err(ApiError {
                    code: ApiErrorCode::InvalidInput,
                    message: "Cleanup execution requires an active cleanup preview ID.".to_owned(),
                });
            };
            (
                ServiceOperation::ExecuteCleanup {
                    preview_id,
                    candidate_ids: req.action.cleanup_candidate_ids.clone(),
                },
                "Cleanup completed",
            )
        }
        AssistantActionKind::EmptyRecycleBin => (
            ServiceOperation::EmptyRecycleBin {
                confirmed: req.user_confirmed,
            },
            "Recycle Bin emptied",
        ),
        AssistantActionKind::SetStartupItemEnabled => {
            let (Some(id), Some(enabled)) = (
                req.action.startup_item_id.clone(),
                req.action.startup_enabled,
            ) else {
                return Err(ApiError {
                    code: ApiErrorCode::InvalidInput,
                    message: "Startup update requires item ID and enabled state.".to_owned(),
                });
            };
            (
                ServiceOperation::SetStartupItemEnabled { id, enabled },
                "Startup item updated",
            )
        }
        AssistantActionKind::ApproveIntegrityBaseline => {
            let Some(path) = req.action.target_paths.first().cloned() else {
                return Err(ApiError {
                    code: ApiErrorCode::InvalidInput,
                    message: "Approving a baseline requires an absolute file path.".to_owned(),
                });
            };
            (
                ServiceOperation::ApproveIntegrityBaseline { path },
                "Integrity baseline recorded",
            )
        }
        AssistantActionKind::CheckIntegrityBaselines => (
            ServiceOperation::CheckIntegrityBaselines,
            "Integrity baseline check finished",
        ),
        _ => unreachable!(),
    };
    Ok(op)
}

fn cancel_active_scan_helper(timeout: Duration) -> Result<AssistantActionResult, ApiError> {
    let active = call_service(&ServiceOperation::GetActiveScan, timeout)?;
    if let ServiceReply::MaybeScanProgress(Some(prog)) = active {
        let _ = call_service(
            &ServiceOperation::CancelScan {
                job_id: prog.job_id.clone(),
            },
            timeout,
        )?;
        Ok(AssistantActionResult {
            executed: true,
            kind: AssistantActionKind::CancelActiveScan,
            summary: format!("Cancellation requested for scan {}", prog.job_id),
            data: serde_json::json!({ "cancelledJobId": prog.job_id }),
            error: None,
        })
    } else {
        Ok(AssistantActionResult {
            executed: false,
            kind: AssistantActionKind::CancelActiveScan,
            summary: "No active scan is currently running.".to_owned(),
            data: serde_json::json!({ "cancelledJobId": null }),
            error: None,
        })
    }
}

fn make_proposal(kind: AssistantActionKind, summary: String) -> AssistantIntentProposal {
    AssistantIntentProposal {
        kind,
        requires_confirmation: kind.requires_user_confirmation(),
        blocked_in_cloud_mode: kind.blocked_in_cloud_mode(),
        target_paths: Vec::new(),
        startup_item_id: None,
        startup_enabled: None,
        cleanup_options: CleanupOptions::default(),
        cleanup_preview_id: None,
        cleanup_candidate_ids: Vec::new(),
        summary,
    }
}

fn msg(lang: AssistantLanguage, en: &str, id: &str) -> String {
    match lang {
        AssistantLanguage::En => en.to_owned(),
        AssistantLanguage::Id => id.to_owned(),
    }
}

fn extract_windows_path(text: &str) -> Option<String> {
    for token in text.split_whitespace() {
        let trimmed = token.trim_matches(|c| matches!(c, '"' | '\'' | ',' | '.'));
        let bytes = trimmed.as_bytes();
        if bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && (bytes[2] == b'\\' || bytes[2] == b'/')
        {
            return Some(trimmed.replace('/', "\\"));
        }
    }
    None
}

/// Converts recent turns into Ollama wire message format bounded to at most 6 recent turns (`E10-F06`).
#[must_use]
pub fn format_recent_messages(
    turns: &[AssistantTurn],
    user_message: &str,
    lang: AssistantLanguage,
) -> Vec<serde_json::Value> {
    let mut messages = vec![serde_json::json!({
        "role": "system",
        "content": system_prompt(lang)
    })];
    let skip = turns.len().saturating_sub(6);
    for t in &turns[skip..] {
        let role = if t.role == "assistant" {
            "assistant"
        } else {
            "user"
        };
        messages.push(serde_json::json!({
            "role": role,
            "content": sanitize_untrusted_text(&t.content, 1200)
        }));
    }
    messages.push(serde_json::json!({
        "role": "user",
        "content": user_message
    }));
    messages
}
