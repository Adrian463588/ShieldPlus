import { Channel, invoke } from '@tauri-apps/api/core';

export type EngineOutcome = 'clean' | 'detected' | 'partial' | 'stale' | 'unavailable' | 'error';
export type EngineStatusState = 'available' | 'stale' | 'unavailable' | 'error' | 'notImplemented';
export type ScanJobStatus = 'running' | 'completed' | 'partial' | 'cancelled' | 'failed';
export type ScanVerdict = 'clean' | 'detected' | 'unknown';

export type EngineStatus = {
  state: EngineStatusState;
  version: string | null;
  signatureVersion: number | null;
  builtAtUnixSeconds: number | null;
  reason: string;
};

export type RuntimeStatus = {
  protection: { state: 'unknown' | 'unsupported' | 'notImplemented'; reason: string };
  clamav: EngineStatus;
  yaraX: EngineStatus;
  windowsService: EngineStatus;
};

export type ScanProgress = {
  jobId: string;
  status: ScanJobStatus;
  currentPath: string | null;
  scannedFiles: number;
  skippedFiles: number;
  detectedFiles: number;
  errorFiles: number;
};

export type ScanFinding = { engine: 'clamAv' | 'yaraX'; path: string; signature: string };
export type ScanIssue = { kind: 'skipped' | 'error'; path: string | null; reason: string };

export type ScanReport = {
  jobId: string;
  status: ScanJobStatus;
  verdict: ScanVerdict;
  clamav: EngineOutcome;
  yaraX: EngineOutcome;
  engineVersion: string | null;
  signatureVersion: number | null;
  signatureBuiltAtUnixSeconds: number | null;
  targets: string[];
  scannedFiles: number;
  skippedFiles: number;
  detectedFiles: number;
  errorFiles: number;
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

export type ScanHistoryPage = { entries: ScanHistoryEntry[]; page: number; hasMore: boolean };

export function getRuntimeStatus(): Promise<RuntimeStatus> {
  return invoke('get_runtime_status');
}

export function getLastScan(): Promise<ScanReport | null> {
  return invoke('get_last_scan');
}

export function getScanHistory(page: number): Promise<ScanHistoryPage> {
  return invoke('get_scan_history', { page });
}

export function getScanReport(jobId: string): Promise<ScanReport | null> {
  return invoke('get_scan_report', { jobId });
}

export function startQuickScan(onProgress: (progress: ScanProgress) => void): Promise<ScanReport> {
  const onProgressChannel = new Channel<ScanProgress>(onProgress);
  return invoke('start_quick_scan', { onProgress: onProgressChannel });
}

export function cancelScan(jobId: string): Promise<void> {
  return invoke('cancel_scan', { jobId });
}

export function readableApiError(error: unknown, fallback: string): string {
  if (error instanceof Error && error.message) return error.message;
  if (typeof error === 'string' && error.trim()) return error;
  if (error && typeof error === 'object' && 'message' in error && typeof error.message === 'string') {
    return error.message;
  }
  return fallback;
}
