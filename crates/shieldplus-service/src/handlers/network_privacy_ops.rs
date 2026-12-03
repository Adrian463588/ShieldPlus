use std::{cmp::Ordering, fs, path::Path, sync::Arc};

use shieldplus_contracts::{
    ipc::{ServiceOperation, ServiceReply, SettingsPatch},
    network::{
        BrowserExtensionStatus, DnsAction, DnsProtectionStatus, DnsRuleEntry, FirewallAction,
        FirewallDirection, FirewallProfile, FirewallRuleDraft, FirewallRuleEntry, NetworkOverview,
    },
    privacy::{PrivacyOverview, VulnerabilityFinding, VulnerabilityReport, VulnerabilitySeverity},
    scan::{ApiError, ApiErrorCode, UpdateChannel},
};
use shieldplus_windows::{
    network::{
        OWNED_RULE_PREFIX, apply_owned_firewall_rule, enable_firewall_profile,
        is_windows_access_denied_error, list_active_connections, list_owned_firewall_rules_checked,
        normalize_firewall_application_path, query_firewall_profiles, remove_owned_firewall_rule,
        rollback_owned_firewall_rules, sanitize_firewall_port_spec, scoped_rule_name,
        validate_firewall_application_path,
    },
    system::{
        audit_exploit_mitigations, read_camera_mic_telemetry, read_os_and_installed_software,
    },
};
use uuid::Uuid;

use super::map_storage_err;
use crate::state::ServiceContext;

const HOSTS_PATH: &str = r"C:\Windows\System32\drivers\etc\hosts";
const HOSTS_START: &str = "# >>> SHIELDPLUS DNS SINKHOLE START";
const HOSTS_END: &str = "# <<< SHIELDPLUS DNS SINKHOLE END";

/// Dispatches firewall, DNS/Web protection, privacy audit, parental filter, and exploit mitigation operations.
///
/// # Errors
/// Returns `ApiError` on unauthorized privileged changes, invalid input, or storage errors.
pub fn handle(ctx: &Arc<ServiceContext>, op: ServiceOperation) -> Result<ServiceReply, ApiError> {
    match op {
        ServiceOperation::GetNetworkOverview => Ok(ServiceReply::NetworkOverview(Box::new(
            build_network_overview(ctx)?,
        ))),
        ServiceOperation::ApplyFirewallRule { draft } => apply_firewall(ctx, &draft),
        ServiceOperation::DeleteFirewallRule {
            id,
            expected_revision,
        } => delete_firewall(ctx, &id, expected_revision),
        ServiceOperation::RollbackFirewallRules => rollback_firewall(ctx),
        ServiceOperation::EnableFirewallProfile { profile } => enable_fw_profile(ctx, profile),
        ServiceOperation::SetDnsProtection {
            enabled,
            apply_hosts_sinkhole,
        } => set_dns_protection(ctx, enabled, apply_hosts_sinkhole),
        ServiceOperation::AddDnsRule {
            domain,
            action,
            category,
        } => add_dns_rule(ctx, &domain, action, &category),
        ServiceOperation::RemoveDnsRule { id } => {
            ctx.storage.remove_dns_rule(&id).map_err(map_storage_err)?;
            Ok(ServiceReply::DnsStatus(build_dns_status(ctx)?))
        }
        ServiceOperation::GetPrivacyOverview => Ok(ServiceReply::PrivacyOverview(Box::new(
            build_privacy_overview(ctx)?,
        ))),
        ServiceOperation::SetParentalPolicy { policy } => {
            let saved = ctx
                .storage
                .save_parental_policy(&policy)
                .map_err(map_storage_err)?;
            ctx.log_event(
                "privacy",
                "info",
                "Local parental filter policy saved",
                &format!(
                    "Enabled={}, categories={}",
                    saved.enabled,
                    saved.blocked_categories.len()
                ),
            );
            Ok(ServiceReply::ParentalPolicy(saved))
        }
        _ => Err(ApiError {
            code: ApiErrorCode::Internal,
            message: "Unrouted network/privacy operation".to_owned(),
        }),
    }
}

fn build_network_overview(ctx: &ServiceContext) -> Result<NetworkOverview, ApiError> {
    let profiles = query_firewall_profiles();
    let stored_rules = ctx.storage.list_firewall_rules().map_err(map_storage_err)?;
    let rules = match list_owned_firewall_rules_checked() {
        Ok(live_windows) => reconcile_live_firewall_rules(ctx, stored_rules, live_windows)?,
        Err(_) => stored_rules,
    };
    let connections = list_active_connections(128);
    let dns = build_dns_status(ctx)?;
    let browser_extension = detect_browser_extension(ctx);
    Ok(NetworkOverview {
        profiles,
        rules,
        connections,
        dns,
        browser_extension,
    })
}

fn reconcile_live_firewall_rules(
    ctx: &ServiceContext,
    stored: Vec<FirewallRuleEntry>,
    live_windows: Vec<FirewallRuleEntry>,
) -> Result<Vec<FirewallRuleEntry>, ApiError> {
    let mut reconciled_names = Vec::new();
    for live in live_windows {
        let display_name = live
            .name
            .strip_prefix(OWNED_RULE_PREFIX)
            .unwrap_or(&live.name)
            .trim()
            .to_owned();
        if display_name.is_empty() {
            continue;
        }
        reconciled_names.push(scoped_rule_name(&display_name).to_ascii_lowercase());
        let existing = stored
            .iter()
            .find(|s| s.name.eq_ignore_ascii_case(&display_name));
        let entry = FirewallRuleEntry {
            id: existing.map_or_else(|| format!("fw-{}", Uuid::new_v4()), |s| s.id.clone()),
            name: display_name,
            application_path: live.application_path,
            direction: live.direction,
            action: live.action,
            profile: live.profile,
            protocol: live.protocol,
            port: live.port,
            enabled: live.enabled,
            revision: existing.map_or(1, |s| s.revision),
            owned_by_shieldplus: true,
            applied_in_windows: true,
        };
        let _ = ctx.storage.upsert_firewall_rule(&entry);
    }

    for stale in stored {
        let expected_scoped = scoped_rule_name(&stale.name).to_ascii_lowercase();
        if !reconciled_names.contains(&expected_scoped) {
            let _ = ctx.storage.delete_firewall_rule(&stale.id);
        }
    }
    ctx.storage.list_firewall_rules().map_err(map_storage_err)
}

fn apply_firewall(
    ctx: &ServiceContext,
    draft: &FirewallRuleDraft,
) -> Result<ServiceReply, ApiError> {
    if draft.name.trim().is_empty() {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Firewall rule name is required.".to_owned(),
        });
    }
    let normalized_protocol = match draft.protocol.trim().to_ascii_uppercase().as_str() {
        "TCP" => "TCP".to_owned(),
        "UDP" => "UDP".to_owned(),
        _ => "ANY".to_owned(),
    };
    let clean_port = match draft.port.as_deref() {
        Some(raw) => sanitize_firewall_port_spec(raw).map_err(|msg| ApiError {
            code: ApiErrorCode::InvalidInput,
            message: msg,
        })?,
        None => None,
    };
    if clean_port.is_some() && normalized_protocol == "ANY" {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Select TCP or UDP protocol when specifying a port.".to_owned(),
        });
    }
    let validated_app =
        validate_firewall_application_path(&draft.application_path).map_err(|msg| ApiError {
            code: ApiErrorCode::InvalidInput,
            message: msg,
        })?;
    let display_app = validated_app.unwrap_or_else(|| "*".to_owned());

    let existing = ctx.storage.list_firewall_rules().map_err(map_storage_err)?;
    let target_id = draft
        .id
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("fw-{}", Uuid::new_v4()));
    let next_rev = if let Some(prev) = existing.iter().find(|r| r.id == target_id) {
        if let Some(expected) = draft.expected_revision
            && expected != prev.revision
        {
            return Err(ApiError {
                code: ApiErrorCode::Conflict,
                message: "Firewall rule was updated concurrently.".to_owned(),
            });
        }
        prev.revision + 1
    } else {
        1
    };

    let entry = FirewallRuleEntry {
        id: target_id,
        name: draft.name.trim().to_owned(),
        application_path: display_app,
        direction: draft.direction,
        action: draft.action,
        profile: draft.profile,
        protocol: normalized_protocol,
        port: clean_port,
        enabled: draft.enabled,
        revision: next_rev,
        owned_by_shieldplus: true,
        applied_in_windows: true,
    };

    apply_owned_firewall_rule(&entry)
        .map_err(|e| map_firewall_err("Windows Firewall policy update failed", &e))?;

    ctx.storage
        .upsert_firewall_rule(&entry)
        .map_err(map_storage_err)?;
    ctx.log_event(
        "firewall",
        "info",
        "Firewall rule applied",
        &format!(
            "Applied ShieldPlus rule {} ({:?})",
            entry.name, entry.action
        ),
    );
    let updated = ctx.storage.list_firewall_rules().map_err(map_storage_err)?;
    Ok(ServiceReply::FirewallRules(updated))
}

fn delete_firewall(
    ctx: &ServiceContext,
    id: &str,
    expected_revision: u64,
) -> Result<ServiceReply, ApiError> {
    let rules = ctx.storage.list_firewall_rules().map_err(map_storage_err)?;
    let Some(rule) = rules.into_iter().find(|r| r.id == id) else {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: format!("Firewall rule '{id}' was not found."),
        });
    };
    if rule.revision != expected_revision {
        return Err(ApiError {
            code: ApiErrorCode::Conflict,
            message: "Firewall rule revision conflict; reload and retry.".to_owned(),
        });
    }
    remove_owned_firewall_rule(&rule.name)
        .map_err(|e| map_firewall_err("Unable to remove Windows Firewall rule", &e))?;
    ctx.storage
        .delete_firewall_rule(id)
        .map_err(map_storage_err)?;
    ctx.log_event(
        "firewall",
        "info",
        "Firewall rule deleted",
        &format!("Removed ShieldPlus rule {}", rule.name),
    );
    let remaining = ctx.storage.list_firewall_rules().map_err(map_storage_err)?;
    Ok(ServiceReply::FirewallRules(remaining))
}

fn rollback_firewall(ctx: &ServiceContext) -> Result<ServiceReply, ApiError> {
    let removed = rollback_owned_firewall_rules()
        .map_err(|e| map_firewall_err("Unable to roll back ShieldPlus firewall rules", &e))?;
    ctx.storage
        .clear_firewall_rules()
        .map_err(map_storage_err)?;
    ctx.log_event(
        "firewall",
        "medium",
        "ShieldPlus firewall rules rolled back",
        &format!("Removed {removed} ShieldPlus-owned firewall rules while preserving OS defaults."),
    );
    Ok(ServiceReply::FirewallRules(Vec::new()))
}

fn enable_fw_profile(
    ctx: &ServiceContext,
    profile: FirewallProfile,
) -> Result<ServiceReply, ApiError> {
    enable_firewall_profile(profile)
        .map_err(|e| map_firewall_err("Unable to enable Windows Firewall profile", &e))?;
    ctx.log_event(
        "firewall",
        "info",
        "Windows Firewall profile enabled",
        &format!("Enabled Windows Firewall protection for {profile:?} profile."),
    );
    Ok(ServiceReply::NetworkOverview(Box::new(
        build_network_overview(ctx)?,
    )))
}

fn map_firewall_err(context: &str, detail: &str) -> ApiError {
    ApiError {
        code: if is_windows_access_denied_error(detail) {
            ApiErrorCode::Unauthorized
        } else {
            ApiErrorCode::InvalidInput
        },
        message: format!("{context}: {detail}"),
    }
}

fn set_dns_protection(
    ctx: &ServiceContext,
    enabled: bool,
    apply_hosts_sinkhole: bool,
) -> Result<ServiceReply, ApiError> {
    let current = ctx.storage.get_settings().map_err(map_storage_err)?;
    ctx.storage
        .update_settings(
            &SettingsPatch {
                dns_protection_enabled: Some(enabled),
                ..SettingsPatch::default()
            },
            current.revision,
        )
        .map_err(map_storage_err)?;

    if apply_hosts_sinkhole {
        let domains = collect_effective_blocked_domains(ctx)?;
        sync_hosts_sinkhole(enabled, &domains)?;
    } else if !enabled && hosts_sinkhole_present() {
        sync_hosts_sinkhole(false, &[])?;
    }

    ctx.log_event(
        "dns",
        "info",
        if enabled {
            "Local DNS protection enabled"
        } else {
            "Local DNS protection disabled"
        },
        "Updated DNS rule evaluation and browser extension domain policies.",
    );
    Ok(ServiceReply::DnsStatus(build_dns_status(ctx)?))
}

fn add_dns_rule(
    ctx: &ServiceContext,
    domain: &str,
    action: DnsAction,
    category: &str,
) -> Result<ServiceReply, ApiError> {
    let normalized = domain
        .trim()
        .trim_start_matches("http://")
        .trim_start_matches("https://");
    let host_only = normalized
        .split('/')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if host_only.is_empty()
        || !host_only.contains('.')
        || host_only == "localhost"
        || host_only.chars().any(|c| c.is_whitespace() || c == '#')
    {
        return Err(ApiError {
            code: ApiErrorCode::InvalidInput,
            message: "Provide a valid domain name (for example, tracker-telemetry.invalid)."
                .to_owned(),
        });
    }
    ctx.storage
        .add_dns_rule(&DnsRuleEntry {
            id: format!("dns-{}", Uuid::new_v4()),
            domain: host_only,
            action,
            category: if category.trim().is_empty() {
                "custom".to_owned()
            } else {
                category.trim().to_owned()
            },
            source: "user".to_owned(),
            enabled: true,
        })
        .map_err(map_storage_err)?;
    Ok(ServiceReply::DnsStatus(build_dns_status(ctx)?))
}

fn build_dns_status(ctx: &ServiceContext) -> Result<DnsProtectionStatus, ApiError> {
    let settings = ctx.storage.get_settings().map_err(map_storage_err)?;
    let custom_rules = ctx.storage.list_dns_rules().map_err(map_storage_err)?;
    let feed = ctx
        .updater
        .load_active_threat_feed(&ctx.storage)
        .ok()
        .flatten();
    let feed_gen = ctx
        .storage
        .list_generations()
        .unwrap_or_default()
        .into_iter()
        .find(|g| g.channel == UpdateChannel::ThreatFeed && g.active);
    let feed_count = feed.as_ref().map_or(0, |f| f.domains.len() as u64);
    let custom_block_count = custom_rules
        .iter()
        .filter(|r| r.enabled && r.action == DnsAction::Block)
        .count() as u64;
    let hosts_active = hosts_sinkhole_present();

    Ok(DnsProtectionStatus {
        enabled: settings.dns_protection_enabled,
        hosts_sinkhole_active: hosts_active,
        feed_version: feed_gen.as_ref().map(|g| g.version.clone()),
        feed_updated_at_unix_seconds: feed_gen.map(|g| g.verified_at_unix_seconds),
        blocked_domains_count: feed_count + custom_block_count,
        custom_rules,
        doh_limitation_note: "Local hosts sinkhole and Manifest V3 browser rules cannot filter encrypted DoH or third-party VPN DNS tunnels without OS resolver integration.".to_owned(),
        resolver_status: if hosts_active {
            "Hosts sinkhole & verified feed active".to_owned()
        } else if settings.dns_protection_enabled {
            "Verified feed policy ready (browser WebExtension + standard-user safe mode)".to_owned()
        } else {
            "Off".to_owned()
        },
    })
}

fn collect_effective_blocked_domains(ctx: &ServiceContext) -> Result<Vec<String>, ApiError> {
    let mut blocked = Vec::new();
    let custom = ctx.storage.list_dns_rules().map_err(map_storage_err)?;
    let allow_set: Vec<String> = custom
        .iter()
        .filter(|r| r.enabled && r.action == DnsAction::Allow)
        .map(|r| r.domain.to_ascii_lowercase())
        .collect();

    if let Some(feed) = ctx
        .updater
        .load_active_threat_feed(&ctx.storage)
        .ok()
        .flatten()
    {
        for item in feed.domains {
            let d = item.domain.to_ascii_lowercase();
            if matches!(item.category.as_str(), "malware" | "phishing" | "tracker")
                && !allow_set.contains(&d)
            {
                blocked.push(d);
            }
        }
    }
    let parental = ctx.storage.get_parental_policy().map_err(map_storage_err)?;
    if parental.enabled {
        for domain in parental.custom_blocked_domains {
            let lower = domain.to_ascii_lowercase();
            if !parental
                .allowed_exceptions
                .iter()
                .any(|ex| ex.eq_ignore_ascii_case(&lower))
            {
                blocked.push(lower);
            }
        }
    }
    for rule in custom {
        if rule.enabled && rule.action == DnsAction::Block && !allow_set.contains(&rule.domain) {
            blocked.push(rule.domain);
        }
    }
    blocked.sort();
    blocked.dedup();
    Ok(blocked)
}

fn hosts_sinkhole_present() -> bool {
    fs::read_to_string(HOSTS_PATH)
        .is_ok_and(|content| content.contains(HOSTS_START) && content.contains(HOSTS_END))
}

fn sync_hosts_sinkhole(enabled: bool, domains: &[String]) -> Result<(), ApiError> {
    let raw = fs::read_to_string(HOSTS_PATH).unwrap_or_default();
    let mut kept = Vec::new();
    let mut inside_block = false;
    for line in raw.lines() {
        if line.trim() == HOSTS_START {
            inside_block = true;
            continue;
        }
        if line.trim() == HOSTS_END {
            inside_block = false;
            continue;
        }
        if !inside_block {
            kept.push(line.to_owned());
        }
    }
    if enabled && !domains.is_empty() {
        kept.push(HOSTS_START.to_owned());
        for domain in domains {
            kept.push(format!("0.0.0.0 {domain}"));
        }
        kept.push(HOSTS_END.to_owned());
    }
    let next_body = format!("{}\r\n", kept.join("\r\n"));
    fs::write(HOSTS_PATH, next_body).map_err(|e| ApiError {
        code: ApiErrorCode::Unauthorized,
        message: format!(
            "Unable to update system hosts file (requires administrator elevation): {e}"
        ),
    })
}

fn detect_browser_extension(ctx: &ServiceContext) -> BrowserExtensionStatus {
    let mut browsers = Vec::new();
    let edge = Path::new(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe");
    if edge.is_file() {
        browsers.push("Microsoft Edge".to_owned());
    }
    let chrome = Path::new(r"C:\Program Files\Google\Chrome\Application\chrome.exe");
    if chrome.is_file() {
        browsers.push("Google Chrome".to_owned());
    }
    let (bundle_available, bundle_path) = match &ctx.config.extension_dir {
        Some(path) if path.join("manifest.json").is_file() => {
            (true, Some(path.to_string_lossy().into_owned()))
        }
        _ => (false, None),
    };
    BrowserExtensionStatus {
        bundle_available,
        bundle_path,
        connected_browsers: browsers,
        https_mitm_disabled: true,
        status_label: if bundle_available {
            "Unpacked Manifest V3 extension ready for local installation".to_owned()
        } else {
            "Extension bundle not found alongside binary".to_owned()
        },
        limitation_note: "Uses Manifest V3 declarativeNetRequest without TLS root-certificate injection or HTTPS MITM interception.".to_owned(),
    }
}

fn build_privacy_overview(ctx: &ServiceContext) -> Result<PrivacyOverview, ApiError> {
    let media_audit = read_camera_mic_telemetry();

    let parental_policy = ctx.storage.get_parental_policy().map_err(map_storage_err)?;
    let vulnerability_report = build_vulnerability_report(ctx);
    let mitigations = audit_exploit_mitigations();

    Ok(PrivacyOverview {
        media_audit,
        parental_policy,
        vulnerability_report,
        mitigations,
        antispam_note: "Malicious link/tracker protection applies in the Manifest V3 browser extension; email client plugins are out of scope.".to_owned(),
        memory_rootkit_gate_note: "Kernel memory and rootkit inspection remain gated without a signed Windows kernel driver; user-mode OS mitigation checks run locally.".to_owned(),
    })
}

fn build_vulnerability_report(ctx: &ServiceContext) -> VulnerabilityReport {
    let (os_version, os_build, apps) = read_os_and_installed_software();
    let feed = ctx
        .updater
        .load_active_vuln_feed(&ctx.storage)
        .ok()
        .flatten();
    let feed_gen = ctx
        .storage
        .list_generations()
        .unwrap_or_default()
        .into_iter()
        .find(|g| g.channel == UpdateChannel::ThreatFeed && g.active);

    let mut findings = Vec::new();
    let mut unknown_version_apps = 0_u64;

    for (name, ver_raw) in &apps {
        let ver = ver_raw.trim();
        if ver.is_empty() {
            unknown_version_apps += 1;
            continue;
        }
        let Some(advisories) = feed.as_ref().map(|f| &f.advisories) else {
            continue;
        };
        let lower_name = name.to_ascii_lowercase();
        for adv in advisories {
            if lower_name.contains(&adv.package_pattern.to_ascii_lowercase())
                && compare_versions(ver, &adv.fixed_version) == Some(Ordering::Less)
            {
                let severity = match adv.severity.as_str() {
                    "critical" => VulnerabilitySeverity::Critical,
                    "high" => VulnerabilitySeverity::High,
                    "medium" => VulnerabilitySeverity::Medium,
                    _ => VulnerabilitySeverity::Low,
                };
                findings.push(VulnerabilityFinding {
                    id: format!("vuln-{}-{}", adv.cve_id, findings.len()),
                    software_name: name.clone(),
                    installed_version: ver.to_owned(),
                    fixed_version: Some(adv.fixed_version.clone()),
                    advisory_id: adv.cve_id.clone(),
                    severity,
                    confidence: adv.confidence.clone(),
                    evidence: format!(
                        "{name} {ver} < fixed {} ({})",
                        adv.fixed_version, adv.source
                    ),
                    remediation: format!(
                        "Update {name} to {} or later via vendor installer.",
                        adv.fixed_version
                    ),
                });
            }
        }
    }

    VulnerabilityReport {
        os_version,
        os_build,
        feed_version: feed_gen.as_ref().map(|g| g.version.clone()),
        feed_built_at_unix_seconds: feed_gen.map(|g| g.verified_at_unix_seconds),
        feed_stale: false,
        scanned_apps: apps.len() as u64,
        unknown_version_apps,
        findings,
        limitations: "Evaluates Windows uninstall registry software entries against the local signed advisory catalog; portable executables are excluded.".to_owned(),
    }
}

/// Compares dotted numeric version tuples (`24.08` vs `24.9` -> `Less`).
#[must_use]
pub fn compare_versions(installed: &str, fixed: &str) -> Option<Ordering> {
    let parse_nums = |raw: &str| -> Vec<u64> {
        raw.split(|c: char| !c.is_ascii_digit())
            .filter(|part| !part.is_empty())
            .filter_map(|part| part.parse::<u64>().ok())
            .collect()
    };
    let a = parse_nums(installed);
    let b = parse_nums(fixed);
    if a.is_empty() || b.is_empty() {
        return None;
    }
    let len = a.len().max(b.len());
    for idx in 0..len {
        let av = a.get(idx).copied().unwrap_or(0);
        let bv = b.get(idx).copied().unwrap_or(0);
        match av.cmp(&bv) {
            Ordering::Equal => {}
            ord => return Some(ord),
        }
    }
    Some(Ordering::Equal)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElevatedCliCommand {
    FirewallApply(FirewallRuleEntry),
    FirewallRemove { name: String },
    FirewallRollback,
    FirewallEnableProfile { profile: FirewallProfile },
    SyncHosts { enabled: bool, domains: Vec<String> },
}

/// Parses strictly typed, non-shell elevated CLI flags passed when UAC elevation (`runas`) runs
/// `shieldplus-service.exe` for a one-shot firewall or hosts update.
///
/// # Errors
/// Returns an error string when required flags are missing or fail strict domain/port/enum validation.
#[must_use]
pub fn parse_elevated_cli_args(args: &[String]) -> Option<Result<ElevatedCliCommand, String>> {
    let first = args.first()?.as_str();
    match first {
        "--elevated-firewall-apply" => Some(parse_elevated_firewall_apply(&args[1..])),
        "--elevated-firewall-remove" => Some(parse_elevated_firewall_remove(&args[1..])),
        "--elevated-firewall-rollback" => Some(Ok(ElevatedCliCommand::FirewallRollback)),
        "--elevated-firewall-enable-profile" => Some(parse_elevated_enable_profile(&args[1..])),
        "--elevated-sync-hosts" => Some(parse_elevated_sync_hosts(&args[1..])),
        _ => None,
    }
}

/// Executes one-shot elevated `ShieldPlus` Windows Firewall or hosts sinkhole helper commands.
#[must_use]
pub fn run_elevated_cli_helper(args: &[String]) -> Option<Result<(), String>> {
    let parsed = parse_elevated_cli_args(args)?;
    let cmd = match parsed {
        Ok(c) => c,
        Err(e) => return Some(Err(e)),
    };
    Some(match cmd {
        ElevatedCliCommand::FirewallApply(entry) => apply_owned_firewall_rule(&entry),
        ElevatedCliCommand::FirewallRemove { name } => remove_owned_firewall_rule(&name),
        ElevatedCliCommand::FirewallRollback => rollback_owned_firewall_rules().map(|_| ()),
        ElevatedCliCommand::FirewallEnableProfile { profile } => enable_firewall_profile(profile),
        ElevatedCliCommand::SyncHosts { enabled, domains } => {
            sync_hosts_sinkhole(enabled, &domains).map_err(|e| e.message)
        }
    })
}

fn parse_elevated_enable_profile(args: &[String]) -> Result<ElevatedCliCommand, String> {
    let profile = match read_flag_value(args, "--profile")
        .unwrap_or("all")
        .to_ascii_lowercase()
        .as_str()
    {
        "domain" => FirewallProfile::Domain,
        "private" => FirewallProfile::Private,
        "public" => FirewallProfile::Public,
        "all" => FirewallProfile::All,
        other => return Err(format!("Unsupported --profile '{other}'")),
    };
    Ok(ElevatedCliCommand::FirewallEnableProfile { profile })
}

fn read_flag_value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    let pos = args.iter().position(|a| a == flag)?;
    args.get(pos + 1).map(String::as_str)
}

fn parse_elevated_firewall_apply(args: &[String]) -> Result<ElevatedCliCommand, String> {
    let name = read_flag_value(args, "--name")
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 160 && !s.chars().any(char::is_control))
        .ok_or_else(|| "Missing or invalid --name".to_owned())?
        .to_owned();
    let raw_app = read_flag_value(args, "--app").unwrap_or("*");
    if raw_app.chars().any(char::is_control) {
        return Err("Invalid control character in --app".to_owned());
    }
    let application_path =
        normalize_firewall_application_path(raw_app).unwrap_or_else(|| "*".to_owned());
    let direction = match read_flag_value(args, "--direction")
        .unwrap_or("outbound")
        .to_ascii_lowercase()
        .as_str()
    {
        "inbound" => FirewallDirection::Inbound,
        "outbound" => FirewallDirection::Outbound,
        other => return Err(format!("Unsupported --direction '{other}'")),
    };
    let action = match read_flag_value(args, "--action")
        .unwrap_or("block")
        .to_ascii_lowercase()
        .as_str()
    {
        "allow" => FirewallAction::Allow,
        "block" => FirewallAction::Block,
        other => return Err(format!("Unsupported --action '{other}'")),
    };
    let profile = match read_flag_value(args, "--profile")
        .unwrap_or("all")
        .to_ascii_lowercase()
        .as_str()
    {
        "domain" => FirewallProfile::Domain,
        "private" => FirewallProfile::Private,
        "public" => FirewallProfile::Public,
        "all" => FirewallProfile::All,
        other => return Err(format!("Unsupported --profile '{other}'")),
    };
    let protocol = match read_flag_value(args, "--protocol")
        .unwrap_or("ANY")
        .to_ascii_uppercase()
        .as_str()
    {
        "TCP" => "TCP".to_owned(),
        "UDP" => "UDP".to_owned(),
        "ANY" => "ANY".to_owned(),
        other => return Err(format!("Unsupported --protocol '{other}'")),
    };
    let port = match read_flag_value(args, "--port") {
        Some(raw) => sanitize_firewall_port_spec(raw)?,
        None => None,
    };
    if port.is_some() && protocol == "ANY" {
        return Err("Protocol must be TCP or UDP when --port is specified.".to_owned());
    }
    let enabled = match read_flag_value(args, "--enabled").unwrap_or("true") {
        "true" => true,
        "false" => false,
        other => return Err(format!("Unsupported --enabled '{other}'")),
    };

    Ok(ElevatedCliCommand::FirewallApply(FirewallRuleEntry {
        id: String::new(),
        name,
        application_path,
        direction,
        action,
        profile,
        protocol,
        port,
        enabled,
        revision: 1,
        owned_by_shieldplus: true,
        applied_in_windows: true,
    }))
}

fn parse_elevated_firewall_remove(args: &[String]) -> Result<ElevatedCliCommand, String> {
    let name = read_flag_value(args, "--name")
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 160 && !s.chars().any(char::is_control))
        .ok_or_else(|| "Missing or invalid --name".to_owned())?
        .to_owned();
    Ok(ElevatedCliCommand::FirewallRemove { name })
}

fn parse_elevated_sync_hosts(args: &[String]) -> Result<ElevatedCliCommand, String> {
    let enabled = match read_flag_value(args, "--enabled").unwrap_or("false") {
        "true" => true,
        "false" => false,
        other => return Err(format!("Unsupported --enabled '{other}'")),
    };
    let mut domains = Vec::new();
    if let Some(csv) = read_flag_value(args, "--domains") {
        for raw in csv.split(',') {
            let d = raw.trim().to_ascii_lowercase();
            if d.is_empty() {
                continue;
            }
            if !d.contains('.')
                || d == "localhost"
                || d.len() > 253
                || !d
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
            {
                return Err(format!("Rejected unsafe domain '{d}' for hosts sync."));
            }
            domains.push(d);
        }
    }
    Ok(ElevatedCliCommand::SyncHosts { enabled, domains })
}

#[cfg(test)]
mod tests {
    use super::{ElevatedCliCommand, parse_elevated_cli_args};
    use shieldplus_contracts::network::{FirewallAction, FirewallDirection, FirewallProfile};

    #[test]
    fn parses_typed_elevated_firewall_and_hosts_cli_strictly() {
        let apply_args: Vec<String> = [
            "--elevated-firewall-apply",
            "--name",
            "Block Telemetry",
            "--app",
            "*",
            "--direction",
            "outbound",
            "--action",
            "block",
            "--profile",
            "all",
            "--protocol",
            "TCP",
            "--port",
            "443",
            "--enabled",
            "true",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        let Some(Ok(ElevatedCliCommand::FirewallApply(rule))) =
            parse_elevated_cli_args(&apply_args)
        else {
            panic!("expected FirewallApply");
        };
        assert_eq!(rule.name, "Block Telemetry");
        assert_eq!(rule.application_path, "*");
        assert_eq!(rule.direction, FirewallDirection::Outbound);
        assert_eq!(rule.action, FirewallAction::Block);
        assert_eq!(rule.profile, FirewallProfile::All);
        assert_eq!(rule.protocol, "TCP");
        assert_eq!(rule.port.as_deref(), Some("443"));
        assert!(rule.enabled);

        let bad_hosts: Vec<String> = [
            "--elevated-sync-hosts",
            "--enabled",
            "true",
            "--domains",
            "evil.test\n127.0.0.1 bank.com",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        assert!(matches!(parse_elevated_cli_args(&bad_hosts), Some(Err(_))));
    }
}
