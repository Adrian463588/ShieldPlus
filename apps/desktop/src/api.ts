import { Channel, invoke } from '@tauri-apps/api/core';

export type CapabilityState = 'healthy' | 'degraded' | 'disabled' | 'unknown' | 'unsupported' | 'notImplemented';
export type EngineStatusState = 'available' | 'stale' | 'unavailable' | 'error' | 'notImplemented';
export type EngineOutcome = 'clean' | 'detected' | 'partial' | 'stale' | 'unavailable' | 'error';
export type ScanVerdict = 'clean' | 'detected' | 'unknown';
export type ScanMode = 'quick' | 'full' | 'custom' | 'smart' | 'removable' | 'scheduled' | 'realtime';
export type ScanJobStatus =
  | 'queued'
  | 'preparing'
  | 'running'
  | 'pausing'
  | 'paused'
  | 'resuming'
  | 'cancelling'
  | 'completed'
  | 'partial'
  | 'cancelled'
  | 'failed';
export type ServiceConnectionState = 'scmRunning' | 'localSession' | 'stopped' | 'paused' | 'pending' | 'notInstalled' | 'disconnected' | 'unknown';
export type ResourceProfile = 'balanced' | 'performance' | 'battery' | 'gaming';
export type UsbPolicy = 'ask' | 'autoScan' | 'manual';
export type QuarantineState = 'pending' | 'isolated' | 'restored' | 'deleted' | 'failed';
export type RestoreConflictPolicy = 'failIfExists' | 'renameWithSuffix';
export type ExclusionKind = 'path' | 'folderTree' | 'sha256';
export type UpdateChannel =
  | 'clamAv'
  | 'clamAvEngine'
  | 'yaraRules'
  | 'threatFeed'
  | 'vulnerabilityFeed'
  | 'application';

export type ChannelCheckState =
  | 'neverChecked'
  | 'checking'
  | 'upToDate'
  | 'updateAvailable'
  | 'downloading'
  | 'verifying'
  | 'installing'
  | 'reloading'
  | 'restartRequired'
  | 'updateCompleted'
  | 'checkFailed'
  | 'updateFailed'
  | 'offline'
  | 'unavailable';

export type ScanDriveInfo = {
  rootPath: string;
  label: string;
  driveType: string;
  totalBytes: number;
  freeBytes: number;
};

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
  serviceVersion?: string | null;
  serviceElevated?: boolean;
};

export type ScanRequest = {
  mode: ScanMode;
  targets: string[];
  useSmartCache: boolean;
};

export type ScanProgress = {
  jobId: string;
  status: ScanJobStatus;
  statusDetail?: string | null;
  mode?: ScanMode;
  currentPath: string | null;
  scannedFiles: number;
  filesDiscovered?: number;
  filesAnalyzed?: number;
  skippedFiles: number;
  detectedFiles: number;
  quarantinedFiles?: number;
  failedQuarantines?: number;
  errorFiles: number;
  cachedFiles?: number;
  totalFiles?: number | null;
  startedAtUnixSeconds?: number;
  targets?: string[];
  engineLabel?: string | null;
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
  filesAnalyzed?: number;
  skippedFiles: number;
  detectedFiles: number;
  quarantinedFiles?: number;
  failedQuarantines?: number;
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

export type UpdateChannelStatus = {
  channel: UpdateChannel;
  displayName: string;
  installedVersion: string | null;
  latestVersion: string | null;
  lastCheckedUnixSeconds: number | null;
  lastInstalledUnixSeconds: number | null;
  state: ChannelCheckState;
  source: string;
  verificationStatus: string;
  availableSizeBytes: number | null;
  releaseNotes: string | null;
  downloadUrl: string | null;
  expectedSha256: string | null;
  errorMessage: string | null;
  rollbackAvailable: boolean;
};

export type AppUpdateLaunchInfo = {
  installerPath: string;
  version: string;
  sha256: string;
  note: string;
  launched: boolean;
};

export type UpdateStatusOverview = {
  channels?: UpdateChannelStatus[];
  overallState?: ChannelCheckState;
  lastCheckedUnixSeconds?: number | null;
  appVersion?: string;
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

export type CleanupOptions = {
  includeRecycleBin: boolean;
  includeBrowserCache: boolean;
};

export type RecycleBinInfo = {
  itemCount: number;
  totalBytes: number;
  error: string | null;
};

export type RecycleBinOutcome = {
  deletedItems: number;
  freedBytes: number;
  note: string;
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
  recycleBin?: RecycleBinInfo | null;
};

export type CleanupOutcome = {
  previewId: string;
  deletedFiles: number;
  freedBytes: number;
  skippedFiles: number;
  analyzedFiles?: number;
  eligibleFiles?: number;
  lockedFiles?: number;
  failedFiles?: number;
  durationMs?: number;
  recycleBinFreedBytes?: number;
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
    isHidden?: boolean;
  }[];
  boundedNote: string;
  hiddenCount?: number;
  accessDeniedCount?: number;
  skippedReparseCount?: number;
  cancelled?: boolean;
};

export type StartupItem = {
  id: string;
  name: string;
  command: string;
  publisher: string | null;
  location: string;
  enabled: boolean;
  reversible: boolean;
  impactHint?: string | null;
};

export type DiskHealthMetric = {
  driveLetter: string;
  label: string;
  totalBytes: number;
  freeBytes: number;
  usedPercent: number;
  mediaKind: 'hdd' | 'ssd' | 'removable' | 'unknown';
};

export type HardwareMetrics = {
  capturedAtUnixSeconds: number;
  cpuUsagePercent: number | null;
  memoryTotalBytes: number;
  memoryAvailableBytes: number;
  memoryUsedPercent: number;
  gpuName: string | null;
  gpuVramBytes: number | null;
  cpuTempCelsius: number | null;
  tempStatus: string;
  tempNote: string;
  disks: DiskHealthMetric[];
};

export type SoftwareInventoryItem = {
  name: string;
  version: string | null;
  publisher: string | null;
  installDate: string | null;
  estimatedSizeKb: number | null;
  sourceHive: string;
};

export type OllamaInstallState = 'healthy' | 'installedNotRunning' | 'missing' | 'incompatibleVersion';
export type OllamaCloudState = 'disabledByUser' | 'enabledUnverified' | 'availableChatOnly' | 'authRequired' | 'error';
export type OllamaModelCompatibility = 'compatible' | 'noToolCallingWarning' | 'heavyForHardwareWarning' | 'cloudOnly' | 'incompatible';

export type OllamaModelInfo = {
  name: string;
  sizeBytes: number;
  parameterSize: string | null;
  quantizationLevel: string | null;
  family: string | null;
  isCloud: boolean;
  remoteHost: string | null;
  capabilities: string[];
  compatibility: OllamaModelCompatibility;
  compatibilityNote: string;
  recommendedForRtx2060: boolean;
};

export type OllamaDiscoveryStatus = {
  endpoint: string;
  installState: OllamaInstallState;
  version: string | null;
  binaryPath: string | null;
  modelsDirOverride: string | null;
  recommendedDefaultModel: string;
  activeModel: string | null;
  loadedModels: string[];
  localModels: OllamaModelInfo[];
  cloudModels: OllamaModelInfo[];
  cloudEnabled: boolean;
  cloudState: OllamaCloudState;
  cloudGuidance: string | null;
  lastError: string | null;
};

export type OllamaPullProgress = {
  model: string;
  status: string;
  completedBytes: number;
  totalBytes: number;
  done: boolean;
  error: string | null;
};

export type AssistantActionKind =
  | 'startQuickScan'
  | 'startFullScan'
  | 'startCustomScan'
  | 'cancelActiveScan'
  | 'runFreshclamUpdate'
  | 'checkWindowsUpdates'
  | 'previewCleanup'
  | 'executeCleanup'
  | 'emptyRecycleBin'
  | 'setStartupItemEnabled'
  | 'approveIntegrityBaseline'
  | 'checkIntegrityBaselines'
  | 'getProtectionOverview'
  | 'getNetworkOverview'
  | 'getUpdateStatus'
  | 'getLastScan'
  | 'getStorageAnalysis'
  | 'getHardwareMetrics'
  | 'getStartupItems'
  | 'getInstalledSoftware'
  | 'getAdvancedSecurityOverview'
  | 'explainCapabilities';

export type AssistantIntentProposal = {
  kind: AssistantActionKind;
  requiresConfirmation: boolean;
  blockedInCloudMode: boolean;
  targetPaths: string[];
  startupItemId?: string | null;
  startupEnabled?: boolean | null;
  cleanupOptions: CleanupOptions;
  cleanupPreviewId?: string | null;
  cleanupCandidateIds: string[];
  summary: string;
};

export type AssistantChatRequest = {
  message: string;
  language?: 'en' | 'id';
  model?: string | null;
  allowCloud: boolean;
  maxContextTokens?: number;
  recentTurns?: { role: string; content: string }[];
};

export type AssistantStreamEvent = {
  sessionId: string;
  tokenDelta: string | null;
  done: boolean;
  proposedAction: AssistantIntentProposal | null;
  fallbackNotice: string | null;
  policyBlockedReason: string | null;
  latencyMs: number | null;
  usedModel: string | null;
  usedCloud: boolean;
};

export type AssistantActionExecuteRequest = {
  action: AssistantIntentProposal;
  userConfirmed: boolean;
};

export type AssistantActionResult = {
  executed: boolean;
  kind: AssistantActionKind;
  summary: string;
  data: unknown;
  error: string | null;
};

export type SignatureTrustStatus = 'verified' | 'unsigned' | 'untrusted' | 'revoked' | 'unknown';
export type IntegrityBaselineStatus = 'healthy' | 'modifiedHash' | 'signatureChanged' | 'missing' | 'unknown';

export type IntegrityBaselineEntry = {
  id: string;
  path: string;
  sha256: string;
  sizeBytes: number;
  signatureStatus: SignatureTrustStatus;
  publisher: string | null;
  status: IntegrityBaselineStatus;
  approvedAtUnixSeconds: number;
  lastCheckedUnixSeconds: number;
};

export type CanaryState = {
  enabled: boolean;
  directory: string | null;
  canaryFiles: string[];
  status: 'inactive' | 'armedAlertOnly' | 'triggeredAlert' | 'blockedOrMissing' | 'unknown';
  lastEventUnixSeconds: number | null;
  lastEventDetail: string | null;
};

export type StaticPeInspection = {
  path: string;
  isPe: boolean;
  machine: string | null;
  is64Bit: boolean;
  subsystem: string | null;
  sectionCount: number;
  sectionNames: string[];
  compileTimestampUnix: number | null;
  hasAuthenticodeDir: boolean;
  signatureStatus: SignatureTrustStatus;
  publisher: string | null;
  sha256: string;
  warnings: string[];
  error: string | null;
};

export type CorrelatedThreatRecord = {
  id: string;
  dedupKey: string;
  subjectPath: string;
  sha256: string | null;
  engines: string[];
  severity: string;
  hitCount: number;
  firstSeenUnixSeconds: number;
  lastSeenUnixSeconds: number;
  summary: string;
};

export type RepoAuditEntry = {
  repo: string;
  commitSha: string;
  licenseSpdx: string;
  decision: 'reuse' | 'repair' | 'new' | 'defer' | 'reject' | 'referenceOnly';
  featureIds: string;
  notes: string;
};

export type AdvancedSecurityOverview = {
  baselines: IntegrityBaselineEntry[];
  canary: CanaryState;
  correlatedThreats: CorrelatedThreatRecord[];
  deferred: { capability: string; decision: string; reason: string }[];
  repoAudits: RepoAuditEntry[];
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

export async function getActiveScans(): Promise<ScanProgress[]> {
  return invoke<ScanProgress[]>('get_active_scans');
}

export async function listScanDrives(): Promise<ScanDriveInfo[]> {
  return invoke<ScanDriveInfo[]>('list_scan_drives');
}

export async function pickScanTargets(targetKind: 'files' | 'folder'): Promise<string[]> {
  return invoke<string[]>('pick_scan_targets', { targetKind });
}

export async function pickOfflineBundle(): Promise<string | null> {
  return invoke<string | null>('pick_offline_bundle');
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

export async function startScanJob(
  request: ScanRequest,
  onProgress: (progress: ScanProgress) => void,
): Promise<ScanProgress> {
  const channel = new Channel<ScanProgress>(onProgress);
  return invoke<ScanProgress>('start_scan_job', { request, onProgress: channel });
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
export const checkUpdates = () => invoke<UpdateStatusOverview>('check_updates');
export const runAllUpdates = () => invoke<UpdateStatusOverview>('run_all_updates');
export const runFreshClamUpdate = () => invoke<UpdateStatusOverview>('run_freshclam_update');
export const installAppUpdate = (version: string, confirmed: boolean) =>
  invoke<AppUpdateLaunchInfo>('install_app_update', { version, confirmed });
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
export const enableFirewallProfile = (profile: FirewallProfile) =>
  invoke<NetworkOverview>('enable_firewall_profile', { profile });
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

export const getAdvancedSecurityOverview = () =>
  invoke<AdvancedSecurityOverview>('get_advanced_security_overview');
export const approveIntegrityBaseline = (path: string) =>
  invoke<IntegrityBaselineEntry[]>('approve_integrity_baseline', { path });
export const removeIntegrityBaseline = (id: string) =>
  invoke<IntegrityBaselineEntry[]>('remove_integrity_baseline', { id });
export const checkIntegrityBaselines = () =>
  invoke<IntegrityBaselineEntry[]>('check_integrity_baselines');
export const configureCanaryDir = (directory: string | null, enabled: boolean) =>
  invoke<AdvancedSecurityOverview>('configure_canary_dir', { directory, enabled });
export const inspectFileStatic = (path: string) =>
  invoke<StaticPeInspection>('inspect_file_static', { path });

export const previewCleanupWithOptions = (options: CleanupOptions) =>
  invoke<CleanupPreview>('preview_cleanup_with_options', { options });
export const emptyRecycleBin = (confirmed: boolean) =>
  invoke<RecycleBinOutcome>('empty_recycle_bin', { confirmed });
export const getHardwareMetrics = () => invoke<HardwareMetrics>('get_hardware_metrics');
export const listInstalledSoftware = () =>
  invoke<SoftwareInventoryItem[]>('list_installed_software');

export const ollamaDiscover = (cloudEnabled: boolean) =>
  invoke<OllamaDiscoveryStatus>('ollama_discover', { cloudEnabled });
export const ollamaWarmModel = (model: string) =>
  invoke<void>('ollama_warm_model', { model });
export const ollamaProbeCloud = (model: string, allowCloud: boolean) =>
  invoke<[OllamaCloudState, string]>('ollama_probe_cloud', { model, allowCloud });
export const ollamaPullModel = (
  model: string,
  consented: boolean,
  onProgress: (progress: OllamaPullProgress) => void,
) => {
  const channel = new Channel<OllamaPullProgress>(onProgress);
  return invoke<void>('ollama_pull_model', { request: { model, consented }, onProgress: channel });
};
export const ollamaCancelActive = () => invoke<void>('ollama_cancel_active');
export const assistantChat = (
  request: AssistantChatRequest,
  onEvent: (event: AssistantStreamEvent) => void,
) => {
  const channel = new Channel<AssistantStreamEvent>(onEvent);
  return invoke<AssistantStreamEvent>('assistant_chat', { request, onEvent: channel });
};
export const assistantExecuteAction = (
  request: AssistantActionExecuteRequest,
  cloudActive: boolean,
) => invoke<AssistantActionResult>('assistant_execute_action', { request, cloudActive });
