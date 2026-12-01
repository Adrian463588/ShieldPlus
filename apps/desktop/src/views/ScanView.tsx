import { useCallback, useEffect, useState } from 'react';
import {
  addExclusion,
  cancelScan,
  deleteQuarantine,
  exportScanReport,
  getUpdateStatus,
  importOfflineBundle,
  listExclusions,
  listQuarantine,
  pauseScan,
  quarantineFile,
  readableApiError,
  removeExclusion,
  restoreQuarantine,
  resumeScan,
  rollbackEngineGeneration,
  runFreshClamUpdate,
  type ExclusionEntry,
  type ExclusionKind,
  type QuarantineItem,
  type ScanMode,
  type ScanProgress,
  type ScanReport,
  type UpdateChannel,
  type UpdateStatusOverview,
} from '../api';
import { ScanReportView, scanStatusLabel } from '../ScanReportView';
import { formatBytes, formatUnixTime, triggerTextDownload } from './format';

export function ScanView({
  connected,
  activeTab,
  onTabChange,
  initialCustomTarget,
  initialMode,
  scanPending,
  scanProgress,
  activeReport,
  lastSavedScan,
  onRunScan,
}: {
  connected: boolean;
  activeTab?: string;
  onTabChange: (tab: string) => void;
  initialCustomTarget?: string | null;
  initialMode?: ScanMode;
  scanPending: boolean;
  scanProgress: ScanProgress | null;
  activeReport: ScanReport | null;
  lastSavedScan: ScanReport | null;
  onRunScan: (mode: ScanMode, targets: string[], smartCache: boolean) => void;
}) {
  const tab = activeTab ?? 'run';
  const [mode, setMode] = useState<ScanMode>(initialMode ?? (initialCustomTarget ? 'custom' : 'quick'));
  const [customPath, setCustomPath] = useState(initialCustomTarget ?? '');
  const [smartCache, setSmartCache] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const [quarantine, setQuarantine] = useState<QuarantineItem[]>([]);
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);
  const [exclusions, setExclusions] = useState<ExclusionEntry[]>([]);
  const [excKind, setExcKind] = useState<ExclusionKind>('path');
  const [excValue, setExcValue] = useState('');
  const [excReason, setExcReason] = useState('');
  const [updates, setUpdates] = useState<UpdateStatusOverview | null>(null);
  const [bundlePath, setBundlePath] = useState('');
  const [updatingDefs, setUpdatingDefs] = useState(false);

  const loadTabData = useCallback(async () => {
    if (!connected) return;
    setError(null);
    try {
      if (tab === 'quarantine') {
        setQuarantine(await listQuarantine());
      } else if (tab === 'exclusions') {
        setExclusions(await listExclusions());
      } else if (tab === 'updates') {
        setUpdates(await getUpdateStatus());
      }
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to load scan section data.'));
    }
  }, [connected, tab]);

  useEffect(() => {
    if (!connected) return;
    let cancelled = false;
    if (tab === 'quarantine') {
      void listQuarantine()
        .then((res) => { if (!cancelled) { setQuarantine(res); setError(null); } })
        .catch((r: unknown) => { if (!cancelled) setError(readableApiError(r, 'Unable to load quarantine.')); });
    } else if (tab === 'exclusions') {
      void listExclusions()
        .then((res) => { if (!cancelled) { setExclusions(res); setError(null); } })
        .catch((r: unknown) => { if (!cancelled) setError(readableApiError(r, 'Unable to load exclusions.')); });
    } else if (tab === 'updates') {
      void getUpdateStatus()
        .then((res) => { if (!cancelled) { setUpdates(res); setError(null); } })
        .catch((r: unknown) => { if (!cancelled) setError(readableApiError(r, 'Unable to load updates.')); });
    }
    return () => {
      cancelled = true;
    };
  }, [connected, tab]);

  const handleLaunch = (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    const trimmed = customPath.trim();
    if ((mode === 'custom' || mode === 'smart') && !trimmed) {
      setError('Enter an existing Windows file or folder path to scan.');
      return;
    }
    const targets = trimmed ? trimmed.split(';').map((s) => s.trim()).filter(Boolean) : [];
    onRunScan(mode, targets, smartCache || mode === 'smart');
  };

  const handleQuarantineFinding = async (path: string, signature: string) => {
    setError(null);
    try {
      const item = await quarantineFile(path, signature);
      setNotice(`Moved ${item.originalPath} to Quarantine.`);
      setQuarantine(await listQuarantine());
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to quarantine file.'));
    }
  };

  const handleExport = async (jobId: string) => {
    setError(null);
    try {
      const json = await exportScanReport(jobId, true);
      triggerTextDownload(`shieldplus-scan-${jobId}.json`, json);
      setNotice('Exported redacted scan report.');
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to export scan report.'));
    }
  };

  const progressPct =
    scanProgress?.totalFiles && scanProgress.totalFiles > 0
      ? Math.min(100, Math.round((scanProgress.scannedFiles / scanProgress.totalFiles) * 100))
      : 35;

  const displayedReport = activeReport ?? lastSavedScan;

  return (
    <div>
      <div className="tab-strip" role="tablist" aria-label="Scan sections">
        {[
          ['run', 'Run scan'],
          ['quarantine', 'Quarantine'],
          ['exclusions', 'Exclusions'],
          ['updates', 'Definition updates'],
        ].map(([id, label]) => (
          <button
            key={id}
            type="button"
            role="tab"
            aria-selected={tab === id}
            className={`tab-btn${tab === id ? ' active' : ''}`}
            onClick={() => onTabChange(id)}
          >
            {label}
          </button>
        ))}
      </div>

      {!connected ? (
        <div className="inline-alert info">
          Service not connected. Start the local protection service from Dashboard before running scans or updates.
        </div>
      ) : null}
      {error ? <div className="inline-alert error" role="alert">{error}</div> : null}
      {notice ? <div className="inline-alert info">{notice}</div> : null}

      {tab === 'run' ? (
        <>
          <form className="surface-panel" onSubmit={handleLaunch}>
            <div className="form-grid">
              <div className="field">
                <label htmlFor="scan-mode">Scan mode</label>
                <select
                  id="scan-mode"
                  className="select"
                  value={mode}
                  onChange={(e) => setMode(e.target.value as ScanMode)}
                >
                  <option value="quick">Quick scan</option>
                  <option value="full">Full system scan</option>
                  <option value="custom">Custom path scan</option>
                  <option value="smart">Smart scan (cached)</option>
                </select>
              </div>
              {mode === 'custom' || mode === 'smart' ? (
                <div className="field">
                  <label htmlFor="custom-targets">Folder or file path</label>
                  <input
                    id="custom-targets"
                    className="input"
                    value={customPath}
                    onChange={(e) => setCustomPath(e.target.value)}
                    placeholder="C:\Users\...\Downloads"
                  />
                </div>
              ) : null}
              <label className="checkbox-row">
                <input
                  type="checkbox"
                  checked={smartCache}
                  onChange={(e) => setSmartCache(e.target.checked)}
                />
                <span>Skip unchanged clean files</span>
              </label>
              <button
                type="submit"
                className="btn btn-primary"
                disabled={!connected || scanPending}
              >
                {scanPending ? 'Scanning...' : 'Start scan'}
              </button>
            </div>
          </form>

          {scanPending || scanProgress ? (
            <section className="surface-panel" aria-live="polite">
              <div className="panel-header">
                <div>
                  <h2 className="panel-title">
                    Scan progress · {scanProgress ? scanStatusLabel(scanProgress.status) : 'Starting'}
                  </h2>
                  <p className="muted-note">
                    {scanProgress?.scannedFiles ?? 0} checked · {scanProgress?.cachedFiles ?? 0}{' '}
                    cached · {scanProgress?.detectedFiles ?? 0} detected ·{' '}
                    {scanProgress?.skippedFiles ?? 0} skipped
                  </p>
                </div>
                {scanPending && scanProgress ? (
                  <div className="row-actions">
                    {scanProgress.status === 'paused' ? (
                      <button
                        type="button"
                        className="btn btn-compact"
                        onClick={() => void resumeScan(scanProgress.jobId)}
                      >
                        Resume
                      </button>
                    ) : (
                      <button
                        type="button"
                        className="btn btn-compact"
                        onClick={() => void pauseScan(scanProgress.jobId)}
                      >
                        Pause
                      </button>
                    )}
                    <button
                      type="button"
                      className="btn btn-compact btn-danger"
                      onClick={() => void cancelScan(scanProgress.jobId)}
                    >
                      Cancel
                    </button>
                  </div>
                ) : null}
              </div>
              <div className="progress-track">
                <div className="progress-fill" style={{ width: `${progressPct}%` }} />
              </div>
              {scanProgress?.currentPath ? (
                <p className="muted-note">
                  <code>{scanProgress.currentPath}</code>
                </p>
              ) : null}
            </section>
          ) : null}

          {displayedReport ? (
            <ScanReportView
              report={displayedReport}
              heading={activeReport ? 'Latest scan result' : 'Last saved scan'}
              onQuarantine={(p, sig) => void handleQuarantineFinding(p, sig)}
              onExport={(id) => void handleExport(id)}
            />
          ) : (
            <div className="surface-panel">
              <h2 className="panel-title">No scans recorded yet</h2>
              <p className="muted-note">Run a Quick scan to check Downloads, Desktop, Startup, and Temp folders.</p>
            </div>
          )}
        </>
      ) : null}

      {tab === 'quarantine' ? (
        <section className="surface-panel">
          <div className="panel-header">
            <h2 className="panel-title">Quarantined items</h2>
            <button type="button" className="btn btn-compact" onClick={() => void loadTabData()}>
              Refresh
            </button>
          </div>
          {quarantine.length === 0 ? (
            <p className="muted-note">Quarantine is empty.</p>
          ) : (
            <div className="table-wrap">
              <table className="data-table">
                <thead>
                  <tr>
                    <th>Original path</th>
                    <th>Detection</th>
                    <th>Size</th>
                    <th>State</th>
                    <th>Actions</th>
                  </tr>
                </thead>
                <tbody>
                  {quarantine.map((item) => (
                    <tr key={item.id}>
                      <td><code>{item.originalPath}</code></td>
                      <td>{item.signature}</td>
                      <td>{formatBytes(item.sizeBytes)}</td>
                      <td><span className="badge badge-neutral">{item.state}</span></td>
                      <td>
                        {item.state === 'isolated' ? (
                          <div className="row-actions">
                            <button
                              type="button"
                              className="btn btn-compact"
                              onClick={async () => {
                                await restoreQuarantine(item.id, 'renameWithSuffix');
                                await loadTabData();
                              }}
                            >
                              Restore safe copy
                            </button>
                            {confirmDeleteId === item.id ? (
                              <>
                                <button
                                  type="button"
                                  className="btn btn-compact btn-danger"
                                  onClick={async () => {
                                    await deleteQuarantine(item.id, true);
                                    setConfirmDeleteId(null);
                                    await loadTabData();
                                  }}
                                >
                                  Confirm permanent delete
                                </button>
                                <button
                                  type="button"
                                  className="btn btn-compact"
                                  onClick={() => setConfirmDeleteId(null)}
                                >
                                  Cancel
                                </button>
                              </>
                            ) : (
                              <button
                                type="button"
                                className="btn btn-compact btn-danger"
                                onClick={() => setConfirmDeleteId(item.id)}
                              >
                                Delete
                              </button>
                            )}
                          </div>
                        ) : '—'}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </section>
      ) : null}

      {tab === 'exclusions' ? (
        <>
          <form
            className="surface-panel form-grid"
            onSubmit={async (e) => {
              e.preventDefault();
              setError(null);
              const currentRev = exclusions[0]?.revision ?? 1;
              try {
                const updated = await addExclusion(excKind, excValue, excReason, currentRev);
                setExclusions(updated);
                setExcValue('');
                setExcReason('');
              } catch (reason) {
                setError(readableApiError(reason, 'Unable to save exclusion.'));
              }
            }}
          >
            <div className="field">
              <label htmlFor="exc-kind">Match by</label>
              <select
                id="exc-kind"
                className="select"
                value={excKind}
                onChange={(e) => setExcKind(e.target.value as ExclusionKind)}
              >
                <option value="path">Exact file path</option>
                <option value="folderTree">Folder tree</option>
                <option value="sha256">File SHA-256</option>
              </select>
            </div>
            <div className="field">
              <label htmlFor="exc-value">Target path or hash</label>
              <input
                id="exc-value"
                className="input"
                value={excValue}
                onChange={(e) => setExcValue(e.target.value)}
                placeholder="C:\Tools\VerifiedTool.exe"
              />
            </div>
            <div className="field">
              <label htmlFor="exc-reason">Reason</label>
              <input
                id="exc-reason"
                className="input"
                value={excReason}
                onChange={(e) => setExcReason(e.target.value)}
                placeholder="Verified internal build artifact"
              />
            </div>
            <button type="submit" className="btn btn-primary" disabled={!connected}>
              Add exclusion
            </button>
          </form>

          <section className="surface-panel">
            <h2 className="panel-title">Active exclusions</h2>
            {exclusions.length === 0 ? (
              <p className="muted-note">No scan exclusions configured.</p>
            ) : (
              <div className="table-wrap">
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>Type</th>
                      <th>Value</th>
                      <th>Reason</th>
                      <th>Action</th>
                    </tr>
                  </thead>
                  <tbody>
                    {exclusions.map((ex) => (
                      <tr key={ex.id}>
                        <td>{ex.kind}</td>
                        <td><code>{ex.value}</code></td>
                        <td>{ex.reason}</td>
                        <td>
                          <button
                            type="button"
                            className="btn btn-compact btn-danger"
                            onClick={async () => {
                              try {
                                setExclusions(await removeExclusion(ex.id, ex.revision));
                              } catch (reason) {
                                setError(readableApiError(reason, 'Conflict removing exclusion; refresh and retry.'));
                              }
                            }}
                          >
                            Remove
                          </button>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
          </section>
        </>
      ) : null}

      {tab === 'updates' && updates ? (
        <>
          <section className="surface-panel">
            <div className="panel-header">
              <div>
                <h2 className="panel-title">Virus definitions &amp; signed bundles</h2>
                <p className="muted-note">{updates.offlineModeNote}</p>
              </div>
              <button
                type="button"
                className="btn btn-primary"
                disabled={updatingDefs || !updates.freshclamAvailable}
                onClick={async () => {
                  setUpdatingDefs(true);
                  setError(null);
                  try {
                    setUpdates(await runFreshClamUpdate());
                    setNotice('Signature database updated and verified.');
                  } catch (reason) {
                    setError(readableApiError(reason, 'Unable to update definitions.'));
                  } finally {
                    setUpdatingDefs(false);
                  }
                }}
              >
                {updatingDefs ? 'Updating...' : 'Check & update definitions'}
              </button>
            </div>

            <div className="table-wrap">
              <table className="data-table">
                <thead>
                  <tr>
                    <th>Channel</th>
                    <th>Version</th>
                    <th>Source</th>
                    <th>Verified</th>
                    <th>Action</th>
                  </tr>
                </thead>
                <tbody>
                  {updates.generations.map((g) => (
                    <tr key={g.id}>
                      <td>{g.channel}</td>
                      <td>{g.version}</td>
                      <td>{g.source}</td>
                      <td>{formatUnixTime(g.verifiedAtUnixSeconds)}</td>
                      <td>
                        <button
                          type="button"
                          className="btn btn-compact"
                          onClick={async () => {
                            try {
                              setUpdates(await rollbackEngineGeneration(g.channel as UpdateChannel));
                            } catch (reason) {
                              setError(readableApiError(reason, 'No previous generation available for rollback.'));
                            }
                          }}
                        >
                          Roll back
                        </button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </section>

          <form
            className="surface-panel form-grid"
            onSubmit={async (e) => {
              e.preventDefault();
              if (!bundlePath.trim()) return;
              setError(null);
              try {
                setUpdates(await importOfflineBundle(bundlePath.trim()));
                setBundlePath('');
                setNotice('Signed offline bundle verified and activated.');
              } catch (reason) {
                setError(readableApiError(reason, 'Offline bundle failed verification.'));
              }
            }}
          >
            <div className="field">
              <label htmlFor="offline-zip">Signed offline update archive (.zip)</label>
              <input
                id="offline-zip"
                className="input"
                value={bundlePath}
                onChange={(e) => setBundlePath(e.target.value)}
                placeholder="C:\Updates\shieldplus-rules-v2.zip"
              />
            </div>
            <button type="submit" className="btn btn-primary">Import &amp; verify</button>
          </form>
        </>
      ) : null}
    </div>
  );
}
