import { Channel, invoke } from '@tauri-apps/api/core';

export type CapabilityState = 'healthy' | 'degraded' | 'disabled' | 'unknown' | 'unsupported' | 'notImplemented';
export type EngineStatusState = 'available' | 'stale' | 'unavailable' | 'error' | 'notImplemented';
export type EngineOutcome = 'clean' | 'detected' | 'partial' | 'stale' | 'unavailable' | 'error';
export type ScanVerdict = 'clean' | 'detected' | 'unknown';
export type ScanMode = 'quick' | 'full' | 'custom' | 'smart' | 'removable' | 'scheduled' | 'realtime';
export type ScanJobStatus = 'queued' | 'running' | 'paused' | 'completed' | 'partial' | 'cancelled' | 'failed';
export type ServiceConnectionState = 'scmRunning' | 'localSession' | 'stopped' | 'paused' | 'pending' | 'notInstalled' | 'disconnected' | 'unknown';
export type ResourceProfile = 'balanced' | 'performance' | 'battery' | 'gaming';
export type UsbPolicy = 'ask' | 'autoScan' | 'manual';
export type QuarantineState = 'pending' | 'isolated' | 'restored' | 'deleted' | 'failed';
export type RestoreConflictPolicy = 'failIfExists' | 'renameWithSuffix';
export type ExclusionKind = 'path' | 'folderTree' | 'sha256';
export type UpdateChannel = 'clamAv' | 'yaraRules' | 'threatFeed' | 'vulnerabilityFeed' | 'application';

export type CapabilityStatus = {
  state: CapabilityState;
  reason: string;
};

export type EngineStatus = {
  state: EngineStatusState;
  version: string | null;
  signatureVersion: number | null;
  builtAtUnixSeconds: number | null;
  reason: string;
};

export type RuntimeStatus = {
  protection: CapabilityStatus;
  clamav: EngineStatus;
  yaraX: EngineStatus;
  windowsService: EngineStatus;
  serviceConnection: ServiceConnectionState;
  monitoringActive: boolean;
  usbProtectionReady: boolean;
  firewallActive: boolean | null;
  resourceProfile: ResourceProfile;
};

export type ScanRequest = {
  mode: ScanMode;
  targets: string[];
  useSmartCache: boolean;
};

export type ScanProgress = {
  jobId: string;
  status: ScanJobStatus;
  mode?: ScanMode;
  currentPath: string | null;
  scannedFiles: number;
  skippedFiles: number;
  detectedFiles: number;
  errorFiles: number;
  cachedFiles?: number;
  totalFiles?: number | null;
};

export type ScanFinding = {
  engine: 'clamAv' | 'yaraX';
  path: string;
  signature: string;
  sha256?: string | null;
};

export type ScanIssue = {
  kind: 'skipped' | 'error';
  path: string | null;
  reason: string;
};

export type ScanReport = {
  jobId: string;
  mode?: ScanMode;
  status: ScanJobStatus;
  verdict: ScanVerdict;
  clamav: EngineOutcome;
  yaraX: EngineOutcome;
  engineVersion: string | null;
  signatureVersion: number | null;
  signatureBuiltAtUnixSeconds: number | null;
  yaraGeneration?: string | null;
  targets: string[];
  scannedFiles: number;
  skippedFiles: number;
  detectedFiles: number;
  errorFiles: number;
  cachedFiles?: number;
  startedAtUnixSeconds?: number;
  endedAtUnixSeconds?: number;
  findings: ScanFinding[];
  issues: ScanIssue[];
};

export type ScanHistoryEntry = {
  jobId: string;
  mode: string;
  status: ScanJobStatus;
  endedAtUnixSeconds: number;
  scannedFiles: number;
  skippedFiles: number;
  detectedFiles: number;
  errorFiles: number;
};

export type ScanHistoryPage = {
  entries: ScanHistoryEntry[];
  page: number;
  hasMore: boolean;
};

export type QuarantineItem = {
  id: string;
  vaultId: string;
  originalPath: string;
  sha256: string;
  sizeBytes: number;
  engine: 'clamAv' | 'yaraX';
  signature: string;
  state: QuarantineState;
  createdAtUnixSeconds: number;
  restoredAtUnixSeconds: number | null;
};

export type ExclusionEntry = {
  id: string;
  kind: ExclusionKind;
  value: string;
  reason: string;
  actor: string;
  revision: number;
  createdAtUnixSeconds: number;
};

export type UpdateGeneration = {
  id: string;
  channel: UpdateChannel;
  version: string;
  signatureVersion: number | null;
  source: string;
  manifestHash: string;
  verifiedAtUnixSeconds: number;
  active: boolean;
};

export type UpdateJobSummary = {
  id: string;
  channel: UpdateChannel;
  version: string;
  state: string;
  message: string;
  rebootRequired: boolean;
  timestampUnixSeconds: number;
};

export type UpdateStatusOverview = {
  generations: UpdateGeneration[];
  recentJobs: UpdateJobSummary[];
  freshclamAvailable: boolean;
  offlineModeNote: string;
};

export type MonitoringStatus = {
  enabled: boolean;
  active: boolean;
  watchedPaths: string[];
  queuedEvents: number;
  processedEvents: number;
  overflowReconciliations: number;
  coverageGap: boolean;
  lastEventUnixSeconds: number | null;
  enforcementNote: string;
  policyRevision: number;
};

export type RemovableDevice = {
  volumeId: string;
  deviceId: string;
  label: string;
  mountPoint: string;
  busType: string;
  scanStatus: string;
  lastScannedUnixSeconds: number | null;
};

export type ScanSchedule = {
  id: string;
  name: string;
  mode: ScanMode;
  targets: string[];
  cadence: 'daily' | 'weekly' | 'intervalHours';
  hourUtc: number;
  minuteUtc: number;
  weekday: number | null;
  intervalHours: number | null;
  timezone: string;
  missedRunPolicy: 'runOnceOnResume' | 'skipUntilNext';
  nextRunUnixSeconds: number;
  lastRunUnixSeconds: number | null;
  enabled: boolean;
};

export type BehavioralAlert = {
  id: string;
  category: 'ransomwareBurst' | 'cryptominingHeuristic' | 'persistenceChange';
  severity: 'low' | 'medium' | 'high';
  confidencePercent: number;
  processName: string;
  processId: number | null;
  targetPath: string | null;
  evidence: string;
  heuristicNote: string;
  createdAtUnixSeconds: number;
  status: 'open' | 'dismissed' | 'quarantined' | 'restored';
};

export type ProtectionOverview = {
  monitoring: MonitoringStatus;
  usbPolicy: UsbPolicy;
  devices: RemovableDevice[];
  schedules: ScanSchedule[];
  resourceProfile: ResourceProfile;
  onBattery: boolean | null;
  fullscreenDetected: boolean;
  behavioralMonitoringEnabled: boolean;
  behavioralAlerts: BehavioralAlert[];
  onAccess: {
    status: 'blocked' | 'enforced';
    driverSigned: boolean;
    hvciCompatible: boolean;
    reason: string;
  };
};

export type FirewallProfile = 'domain' | 'private' | 'public' | 'all';
export type FirewallDirection = 'inbound' | 'outbound';
export type FirewallAction = 'allow' | 'block';

export type FirewallProfileStatus = {
  profile: FirewallProfile;
  enabled: boolean | null;
  inboundDefault: string;
  outboundDefault: string;
  source: string;
};

export type FirewallRuleEntry = {
  id: string;
  name: string;
  applicationPath: string;
  direction: FirewallDirection;
  action: FirewallAction;
  profile: FirewallProfile;
  protocol: string;
  port: string | null;
  enabled: boolean;
  revision: number;
  ownedByShieldplus: boolean;
  appliedInWindows: boolean;
};

export type FirewallRuleDraft = {
  id: string | null;
  name: string;
  applicationPath: string;
  direction: FirewallDirection;
  action: FirewallAction;
  profile: FirewallProfile;
  protocol: string;
  port: string | null;
  enabled: boolean;
  expectedRevision: number | null;
};

export type NetworkConnectionEntry = {
  protocol: string;
  localAddr: string;
  localPort: number;
  remoteAddr: string | null;
  remotePort: number | null;
  state: string;
  pid: number;
  processName: string;
  processPath: string | null;
  identityVerified: boolean;
  observedAtUnixSeconds: number;
};

export type DnsRuleEntry = {
  id: string;
  domain: string;
  action: 'block' | 'allow';
  category: string;
  source: string;
  enabled: boolean;
};

export type DnsProtectionStatus = {
  enabled: boolean;
  hostsSinkholeActive: boolean;
  feedVersion: string | null;
  feedUpdatedAtUnixSeconds: number | null;
  blockedDomainsCount: number;
  customRules: DnsRuleEntry[];
  dohLimitationNote: string;
  resolverStatus: string;
};

export type NetworkOverview = {
  profiles: FirewallProfileStatus[];
  rules: FirewallRuleEntry[];
  connections: NetworkConnectionEntry[];
  dns: DnsProtectionStatus;
  browserExtension: {
    bundleAvailable: boolean;
    bundlePath: string | null;
    connectedBrowsers: string[];
    httpsMitmDisabled: boolean;
    statusLabel: string;
    limitationNote: string;
  };
};

export type PrivacyOverview = {
  mediaAudit: {
    cameraApps: number;
    microphoneApps: number;
    activeCameraCount: number;
    activeMicrophoneCount: number;
    entries: {
      deviceKind: 'camera' | 'microphone';
      appId: string;
      appName: string;
      allowed: boolean | null;
      lastUsedUnixSeconds: number | null;
      currentlyInUse: boolean;
      source: string;
    }[];
    telemetryCoverage: string;
    limitations: string;
  };
  parentalPolicy: {
    enabled: boolean;
    blockedCategories: string[];
    customBlockedDomains: string[];
    allowedExceptions: string[];
    revision: number;
    scopeNote: string;
  };
  vulnerabilityReport: {
    osVersion: string;
    osBuild: string;
    feedVersion: string | null;
    feedBuiltAtUnixSeconds: number | null;
    feedStale: boolean;
    scannedApps: number;
    unknownVersionApps: number;
    findings: {
      id: string;
      softwareName: string;
      installedVersion: string;
      fixedVersion: string | null;
      advisoryId: string;
      severity: 'low' | 'medium' | 'high' | 'critical';
      confidence: string;
      evidence: string;
      remediation: string;
    }[];
    limitations: string;
  };
  mitigations: {
    name: string;
    state: 'enabled' | 'disabled' | 'unknown' | 'unsupported';
    source: string;
    detail: string;
  }[];
  antispamNote: string;
  memoryRootkitGateNote: string;
};

export type CleanupPreview = {
  previewId: string;
  createdAtUnixSeconds: number;
  totalBytes: number;
  skippedCount: number;
  candidates: {
    id: string;
    category: string;
    path: string;
    sizeBytes: number;
    fileCount: number;
    reason: string;
  }[];
};

export type CleanupOutcome = {
  previewId: string;
  deletedFiles: number;
  freedBytes: number;
  skippedFiles: number;
  errors: string[];
};

export type StorageAnalysis = {
  rootPath: string;
  totalBytes: number;
  freeBytes: number;
  measuredBytes: number;
  topEntries: {
    path: string;
    name: string;
    sizeBytes: number;
    isDir: boolean;
    itemCount: number;
  }[];
  boundedNote: string;
};

export type StartupItem = {
  id: string;
  name: string;
  command: string;
  publisher: string | null;
  location: string;
  enabled: boolean;
  reversible: boolean;
};

export type ShredPreview = {
  previewId: string;
  createdAtUnixSeconds: number;
  items: {
    path: string;
    sizeBytes: number;
    mediaKind: 'hdd' | 'ssd' | 'removable' | 'unknown';
    allowed: boolean;
    warning: string;
  }[];
};

export type ShredOutcome = {
  previewId: string;
  shreddedFiles: number;
  failedFiles: number;
  messages: string[];
};

export type WindowsUpdateReport = {
  source: string;
  rebootPending: boolean;
  updates: {
    id: string;
    title: string;
    kb: string | null;
    sizeBytes: number | null;
    downloaded: boolean;
    rebootRequired: boolean;
    severity: string | null;
  }[];
  error: string | null;
};

export type DriverInventoryItem = {
  deviceName: string;
  manufacturer: string;
  provider: string;
  driverVersion: string;
  driverDate: string | null;
  infName: string | null;
  signed: boolean | null;
};

export type ActivityEvent = {
  id: string;
  timestampUnixSeconds: number;
  category: string;
  severity: string;
  title: string;
  summary: string;
  correlationId: string;
  redactedDetails: string;
};

export type NotificationItem = {
  id: string;
  timestampUnixSeconds: number;
  severity: string;
  title: string;
  body: string;
  actionRoute: string;
  read: boolean;
};

export type AppSettings = {
  theme: 'system' | 'light' | 'dark';
  language: 'en' | 'id';
  closeToTray: boolean;
  autoQuarantine: boolean;
  usbPolicy: UsbPolicy;
  resourceProfile: ResourceProfile;
  smartScanEnabled: boolean;
  dnsProtectionEnabled: boolean;
  monitoringEnabled: boolean;
  ransomwareMonitoringEnabled: boolean;
  revision: number;
};

export type DiagnosticsSnapshot = {
  serviceMode: string;
  servicePid: number | null;
  pipeName: string;
  databasePathRedacted: string;
  schemaVersion: number;
  clamavVersion: string | null;
  clamavDbVersion: number | null;
  yaraGeneration: string | null;
  recentErrors: string[];
};

export function readableApiError(reason: unknown, fallback: string): string {
  if (typeof reason === 'object' && reason !== null && 'message' in reason) {
    const { message } = reason as { message: unknown };
    if (typeof message === 'string' && message.trim().length > 0) return message;
  }
  return fallback;
}

export async function getRuntimeStatus(): Promise<RuntimeStatus> {
  return invoke<RuntimeStatus>('get_runtime_status');
}

export async function startLocalSession(): Promise<RuntimeStatus> {
  return invoke<RuntimeStatus>('start_local_session');
}

export async function takePendingScanTarget(): Promise<string | null> {
  return invoke<string | null>('take_pending_scan_target');
}

export async function getLastScan(): Promise<ScanReport | null> {
  return invoke<ScanReport | null>('get_last_scan');
}

export async function getActiveScan(): Promise<ScanProgress | null> {
  return invoke<ScanProgress | null>('get_active_scan');
}

export async function getScanHistory(page: number): Promise<ScanHistoryPage> {
  return invoke<ScanHistoryPage>('get_scan_history', { page });
}

export async function getScanReport(jobId: string): Promise<ScanReport | null> {
  return invoke<ScanReport | null>('get_scan_report', { jobId });
}

export async function exportScanReport(jobId: string, redactPaths: boolean): Promise<string> {
  return invoke<string>('export_scan_report', { jobId, redactPaths });
}

export async function startScan(
  request: ScanRequest,
  onProgress: (progress: ScanProgress) => void,
): Promise<ScanReport> {
  const channel = new Channel<ScanProgress>(onProgress);
  return invoke<ScanReport>('start_scan', { request, onProgress: channel });
}

export async function startQuickScan(onProgress: (progress: ScanProgress) => void): Promise<ScanReport> {
  const channel = new Channel<ScanProgress>(onProgress);
  return invoke<ScanReport>('start_quick_scan', { onProgress: channel });
}

export async function pauseScan(jobId: string): Promise<void> {
  return invoke<void>('pause_scan', { jobId });
}

export async function resumeScan(jobId: string): Promise<void> {
  return invoke<void>('resume_scan', { jobId });
}

export async function cancelScan(jobId: string): Promise<void> {
  return invoke<void>('cancel_scan', { jobId });
}

export const listQuarantine = () => invoke<QuarantineItem[]>('list_quarantine');
export const quarantineFile = (path: string, signature: string) =>
  invoke<QuarantineItem>('quarantine_file', { path, signature });
export const restoreQuarantine = (id: string, conflictPolicy: RestoreConflictPolicy) =>
  invoke<QuarantineItem>('restore_quarantine', { id, conflictPolicy });
export const deleteQuarantine = (id: string, confirmed: boolean) =>
  invoke<void>('delete_quarantine', { id, confirmed });

export const listExclusions = () => invoke<ExclusionEntry[]>('list_exclusions');
export const addExclusion = (kind: ExclusionKind, value: string, reason: string, expectedRevision: number) =>
  invoke<ExclusionEntry[]>('add_exclusion', { kind, value, reason, expectedRevision });
export const removeExclusion = (id: string, expectedRevision: number) =>
  invoke<ExclusionEntry[]>('remove_exclusion', { id, expectedRevision });

export const getUpdateStatus = () => invoke<UpdateStatusOverview>('get_update_status');
export const runFreshClamUpdate = () => invoke<UpdateStatusOverview>('run_freshclam_update');
export const importOfflineBundle = (bundlePath: string) =>
  invoke<UpdateStatusOverview>('import_offline_bundle', { bundlePath });
export const rollbackEngineGeneration = (channel: UpdateChannel) =>
  invoke<UpdateStatusOverview>('rollback_engine_generation', { channel });

export const getProtectionOverview = () => invoke<ProtectionOverview>('get_protection_overview');
export const setMonitoringEnabled = (enabled: boolean, expectedRevision: number) =>
  invoke<ProtectionOverview>('set_monitoring_enabled', { enabled, expectedRevision });
export const triggerMonitoringReconcile = () => invoke<ScanProgress | null>('trigger_monitoring_reconcile');
export const setUsbPolicy = (policy: UsbPolicy) => invoke<AppSettings>('set_usb_policy', { policy });
export const scanRemovableDevice = (volumeId: string) =>
  invoke<ScanProgress | null>('scan_removable_device', { volumeId });
export const saveSchedule = (schedule: ScanSchedule) => invoke<ScanSchedule[]>('save_schedule', { schedule });
export const deleteSchedule = (id: string) => invoke<ScanSchedule[]>('delete_schedule', { id });
export const setResourceProfile = (profile: ResourceProfile) =>
  invoke<AppSettings>('set_resource_profile', { profile });
export const setBehavioralMonitoring = (enabled: boolean) =>
  invoke<AppSettings>('set_behavioral_monitoring', { enabled });
export const dismissBehavioralAlert = (id: string) =>
  invoke<BehavioralAlert[]>('dismiss_behavioral_alert', { id });
export const remediateBehavioralAlert = (id: string, quarantineTarget: boolean) =>
  invoke<BehavioralAlert[]>('remediate_behavioral_alert', { id, quarantineTarget });

export const getNetworkOverview = () => invoke<NetworkOverview>('get_network_overview');
export const applyFirewallRule = (draft: FirewallRuleDraft) =>
  invoke<FirewallRuleEntry[]>('apply_firewall_rule', { draft });
export const deleteFirewallRule = (id: string, expectedRevision: number) =>
  invoke<FirewallRuleEntry[]>('delete_firewall_rule', { id, expectedRevision });
export const rollbackFirewallRules = () => invoke<FirewallRuleEntry[]>('rollback_firewall_rules');
export const setDnsProtection = (enabled: boolean, applyHostsSinkhole: boolean) =>
  invoke<DnsProtectionStatus>('set_dns_protection', { enabled, applyHostsSinkhole });
export const addDnsRule = (domain: string, action: 'block' | 'allow', category: string) =>
  invoke<DnsProtectionStatus>('add_dns_rule', { domain, action, category });
export const removeDnsRule = (id: string) => invoke<DnsProtectionStatus>('remove_dns_rule', { id });

export const getPrivacyOverview = () => invoke<PrivacyOverview>('get_privacy_overview');
export const setParentalPolicy = (policy: PrivacyOverview['parentalPolicy']) =>
  invoke<PrivacyOverview['parentalPolicy']>('set_parental_policy', { policy });

export const previewCleanup = () => invoke<CleanupPreview>('preview_cleanup');
export const executeCleanup = (previewId: string, candidateIds: string[]) =>
  invoke<CleanupOutcome>('execute_cleanup', { previewId, candidateIds });
export const analyzeStorage = (rootPath: string | null) =>
  invoke<StorageAnalysis>('analyze_storage', { rootPath });
export const listStartupItems = () => invoke<StartupItem[]>('list_startup_items');
export const setStartupItemEnabled = (id: string, enabled: boolean) =>
  invoke<StartupItem[]>('set_startup_item_enabled', { id, enabled });
export const previewShred = (paths: string[]) => invoke<ShredPreview>('preview_shred', { paths });
export const executeShred = (previewId: string, confirmed: boolean) =>
  invoke<ShredOutcome>('execute_shred', { previewId, confirmed });
export const checkWindowsUpdates = () => invoke<WindowsUpdateReport>('check_windows_updates');
export const listDrivers = () => invoke<DriverInventoryItem[]>('list_drivers');

export const listActivityEvents = (category: string | null, page: number) =>
  invoke<{ entries: ActivityEvent[]; page: number; hasMore: boolean }>('list_activity_events', {
    category,
    page,
  });
export const exportActivityEvents = (redactPaths: boolean) =>
  invoke<string>('export_activity_events', { redactPaths });
export const listNotifications = () => invoke<NotificationItem[]>('list_notifications');
export const markNotificationRead = (id: string) =>
  invoke<NotificationItem[]>('mark_notification_read', { id });

export const getSettings = () => invoke<AppSettings>('get_settings');
export const updateSettings = (patch: Partial<Omit<AppSettings, 'revision'>>, expectedRevision: number) =>
  invoke<AppSettings>('update_settings', { patch, expectedRevision });
export const getDiagnostics = () => invoke<DiagnosticsSnapshot>('get_diagnostics');

export type FileObservation = {
  bytes: number;
  sha256: string;
  peMachine: number | null;
  peSectionCount: number | null;
  signature: 'verifiedOffline' | 'noEmbeddedSignature' | 'unverified' | 'notApplicable';
  publisher: string | null;
};

export type DeviceSample = {
  cpuPercent: number | null;
  memoryTotalBytes: number | null;
  memoryAvailableBytes: number | null;
  disks: { root: string; totalBytes: number; freeBytes: number }[];
};

export const getDeviceSample = () => invoke<DeviceSample>('get_device_sample');
export type InstalledSoftware = { name: string; version: string | null; publisher: string | null };
export const getSoftwareInventory = () => invoke<InstalledSoftware[]>('get_software_inventory');
export const inspectLocalFile = (path: string) => invoke<FileObservation>('inspect_local_file', { path });
export type SavedBaseline = {
  path: string;
  revision: string;
  approvedAt: number;
  observation: FileObservation;
  previous: { approvedAt: number; sha256: string }[];
};
export const getIntegrityBaseline = () => invoke<SavedBaseline | null>('get_integrity_baseline');
export const saveIntegrityBaseline = (path: string, sha256: string, revision: string | null) =>
  invoke<SavedBaseline>('save_integrity_baseline', { approval: { path, sha256, revision } });
export const removeIntegrityBaseline = (revision: string | null) =>
  invoke<void>('remove_integrity_baseline', { revision });
