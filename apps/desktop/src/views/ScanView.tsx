import { useCallback, useEffect, useRef, useState } from 'react';
import {
  addExclusion,
  cancelScan,
  checkUpdates,
  deleteQuarantine,
  exportScanReport,
  getScanHistory,
  getScanReport,
  getUpdateStatus,
  importOfflineBundle,
  installAppUpdate,
  listExclusions,
  listQuarantine,
  listScanDrives,
  pauseScan,
  pickOfflineBundle,
  pickScanTargets,
  quarantineFile,
  readableApiError,
  removeExclusion,
  restoreQuarantine,
  resumeScan,
  rollbackEngineGeneration,
  runAllUpdates,
  runFreshClamUpdate,
  type ChannelCheckState,
  type ExclusionEntry,
  type ExclusionKind,
  type QuarantineItem,
  type ScanDriveInfo,
  type ScanHistoryEntry,
  type ScanMode,
  type ScanProgress,
  type ScanReport,
  type UpdateChannel,
  type UpdateChannelStatus,
  type UpdateStatusOverview,
} from '../api';
import { CustomFolderIcon, NavIcon, QuickScanIcon, UpdatesIcon } from '../components/Icons';
import { ScanReportView, scanStatusLabel } from '../ScanReportView';
import { formatBytes, formatUnixTime, triggerTextDownload } from './format';

function formatElapsedSeconds(seconds: number): string {
  const s = Math.max(0, Math.floor(seconds));
  const m = Math.floor(s / 60);
  const rem = s % 60;
  return m > 0 ? `${m}m ${rem}s` : `${rem}s`;
}

function scanJobHeading(job: ScanProgress, idLang: boolean): string {
  const driveTarget = job.targets?.[0]?.replace(/\\+$/, '');
  switch (job.mode) {
    case 'full':
      return driveTarget
        ? `${idLang ? 'Pemindaian penuh' : 'Full scan'} — ${driveTarget}`
        : idLang
          ? 'Pemindaian penuh'
          : 'Full scan';
    case 'custom':
      return idLang ? 'Pemindaian khusus' : 'Custom scan';
    case 'smart':
      return idLang ? 'Pemindaian cerdas' : 'Smart scan';
    case 'removable':
      return idLang ? 'Pemindaian USB' : 'Removable drive scan';
    case 'scheduled':
      return idLang ? 'Pemindaian terjadwal' : 'Scheduled scan';
    default:
      return idLang ? 'Pemindaian cepat' : 'Quick scan';
  }
}

function channelStateText(state: ChannelCheckState, idLang: boolean): { text: string; badgeClass: string } {
  switch (state) {
    case 'upToDate':
    case 'updateCompleted':
      return { text: idLang ? 'Sudah versi terbaru' : 'Up to date', badgeClass: 'badge badge-healthy' };
    case 'updateAvailable':
      return { text: idLang ? 'Pembaruan tersedia' : 'Update available', badgeClass: 'badge badge-warning' };
    case 'restartRequired':
      return { text: idLang ? 'Perlu mulai ulang' : 'Restart required', badgeClass: 'badge badge-warning' };
    case 'offline':
      return { text: idLang ? 'Sedang luring' : 'Offline', badgeClass: 'badge badge-warning' };
    case 'checkFailed':
    case 'updateFailed':
      return { text: idLang ? 'Gagal memeriksa' : 'Check failed', badgeClass: 'badge badge-danger' };
    case 'unavailable':
      return { text: idLang ? 'Tidak terpasang' : 'Unavailable', badgeClass: 'badge badge-neutral' };
    case 'checking':
    case 'downloading':
    case 'verifying':
    case 'installing':
    case 'reloading':
      return { text: idLang ? 'Memproses...' : 'Checking...', badgeClass: 'badge badge-neutral' };
    default:
      return { text: idLang ? 'Belum diperiksa' : 'Ready to check', badgeClass: 'badge badge-neutral' };
  }
}

export function ScanView({
  connected,
  activeTab,
  onTabChange,
  initialCustomTarget,
  activeScans,
  activeReport,
  lastSavedScan,
  scanHistoryRevision,
  language,
  onSelectReport,
  onRunScan,
  onRefreshScans,
}: {
  connected: boolean;
  activeTab?: string;
  onTabChange: (tab: string) => void;
  initialCustomTarget?: string | null;
  activeScans: ScanProgress[];
  activeReport: ScanReport | null;
  lastSavedScan: ScanReport | null;
  scanHistoryRevision: number;
  language: 'en' | 'id';
  onSelectReport: (report: ScanReport) => void;
  onRunScan: (mode: ScanMode, targets: string[], smartCache: boolean) => void;
  onRefreshScans: () => void;
}) {
  const idLang = language === 'id';
  const tab = activeTab ?? 'run';
  const [customPath, setCustomPath] = useState(initialCustomTarget ?? '');
  const [showCustomInput, setShowCustomInput] = useState(Boolean(initialCustomTarget));
  const [selectedCustomTargets, setSelectedCustomTargets] = useState<string[]>(
    initialCustomTarget ? [initialCustomTarget] : [],
  );
  const [smartCache, setSmartCache] = useState(true);
  const [drives, setDrives] = useState<ScanDriveInfo[]>([]);
  const [selectedDrives, setSelectedDrives] = useState<string[]>([]);
  const [expandedJobId, setExpandedJobId] = useState<string | null>(null);
  const [historyEntries, setHistoryEntries] = useState<ScanHistoryEntry[]>([]);
  const [nowSec, setNowSec] = useState(() => Math.floor(Date.now() / 1000));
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
  const [checkingUpdates, setCheckingUpdates] = useState(false);
  const [updatingDefs, setUpdatingDefs] = useState(false);
  const [installingApp, setInstallingApp] = useState(false);
  const [confirmAppChannel, setConfirmAppChannel] = useState<UpdateChannelStatus | null>(null);
  const [showAdvancedUpdates, setShowAdvancedUpdates] = useState(false);
  const appDialogRef = useRef<HTMLDialogElement | null>(null);

  useEffect(() => {
    const dlg = appDialogRef.current;
    if (!dlg) return;
    if (confirmAppChannel && !dlg.open) dlg.showModal();
    else if (!confirmAppChannel && dlg.open) dlg.close();
  }, [confirmAppChannel]);

  useEffect(() => {
    if (activeScans.length === 0) return;
    const id = window.setInterval(() => {
      setNowSec(Math.floor(Date.now() / 1000));
    }, 1000);
    return () => window.clearInterval(id);
  }, [activeScans.length]);

  const loadTabData = useCallback(async () => {
    if (!connected) return;
    setError(null);
    try {
      if (tab === 'run') {
        const [driveList, hist] = await Promise.all([
          listScanDrives().catch(() => []),
          getScanHistory(0).catch(() => ({ entries: [], page: 0, hasMore: false })),
        ]);
        setDrives(driveList);
        setSelectedDrives((prev) =>
          prev.length > 0 ? prev : driveList.map((d) => d.rootPath),
        );
        setHistoryEntries(hist.entries);
      } else if (tab === 'quarantine') {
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
    if (tab === 'run') {
      void Promise.all([
        listScanDrives().catch(() => []),
        getScanHistory(0).catch(() => ({ entries: [], page: 0, hasMore: false })),
      ]).then(([driveList, hist]) => {
        if (cancelled) return;
        setDrives(driveList);
        setSelectedDrives((prev) =>
          prev.length > 0 ? prev : driveList.map((d) => d.rootPath),
        );
        setHistoryEntries(hist.entries);
      });
    } else if (tab === 'quarantine') {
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
  }, [connected, tab, scanHistoryRevision]);

  const handleBrowseCustom = async (kind: 'files' | 'folder') => {
    setError(null);
    try {
      const picked = await pickScanTargets(kind);
      if (picked.length > 0) {
        setSelectedCustomTargets(picked);
        setCustomPath(picked.join('; '));
      }
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to open Windows file picker.'));
    }
  };

  const handleLaunchQuick = () => {
    setError(null);
    onRunScan('quick', [], smartCache);
  };

  const handleLaunchFull = () => {
    setError(null);
    const targets = selectedDrives.length > 0 ? selectedDrives : drives.map((d) => d.rootPath);
    onRunScan('full', targets, smartCache);
  };

  const handleLaunchCustom = (e?: React.FormEvent) => {
    e?.preventDefault();
    setError(null);
    const manualList = customPath
      .split(';')
      .map((s) => s.trim())
      .filter(Boolean);
    const targets = manualList.length > 0 ? manualList : selectedCustomTargets;
    if (targets.length === 0) {
      setError(
        idLang
          ? 'Pilih file/folder atau masukkan path Windows sebelum memindai.'
          : 'Select files/folders or enter an existing Windows path before starting.',
      );
      return;
    }
    onRunScan('custom', targets, smartCache);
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

  const primaryJob =
    activeScans.find((j) => j.jobId === expandedJobId) ?? activeScans[0] ?? null;
  const secondaryJobs = activeScans.filter((j) => j.jobId !== primaryJob?.jobId);
  const displayedReport = activeReport ?? lastSavedScan;

  return (
    <div>
      <div className="tab-strip" role="tablist" aria-label="Scan sections">
        {[
          ['run', idLang ? 'Pemindaian' : 'Run scan'],
          ['quarantine', idLang ? 'Karantina' : 'Quarantine'],
          ['exclusions', idLang ? 'Pengecualian' : 'Exclusions'],
          ['updates', idLang ? 'Pusat pembaruan' : 'Update center'],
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
          {idLang
            ? 'Layanan perlindungan belum terhubung. Jalankan layanan lokal dari Dashboard terlebih dahulu.'
            : 'Service not connected. Start the local protection service from Dashboard before running scans or updates.'}
        </div>
      ) : null}
      {error ? <div className="inline-alert error" role="alert">{error}</div> : null}
      {notice ? <div className="inline-alert info">{notice}</div> : null}

      {tab === 'run' ? (
        <>
          <section className="scan-mode-cards" aria-label={idLang ? 'Pilih mode pemindaian' : 'Scan modes'}>
            <div className="scan-mode-card">
              <div className="scan-mode-head">
                <QuickScanIcon size={20} />
                <div>
                  <h2 className="scan-mode-title">{idLang ? 'Pemindaian cepat' : 'Quick scan'}</h2>
                  <p className="scan-mode-desc">
                    {idLang ? 'Scan lokasi berisiko tinggi' : 'Scan high-risk folders & startup'}
                  </p>
                </div>
              </div>
              <button
                type="button"
                className="btn"
                disabled={!connected || activeScans.length >= 3}
                onClick={handleLaunchQuick}
              >
                {idLang ? 'Mulai pindai' : 'Start scan'}
              </button>
            </div>

            <div className="scan-mode-card">
              <div>
                <div className="scan-mode-head">
                  <NavIcon id="scan" size={20} />
                  <div>
                    <h2 className="scan-mode-title">{idLang ? 'Pemindaian penuh' : 'Full scan'}</h2>
                    <p className="scan-mode-desc">
                      {idLang ? 'Scan seluruh drive terpilih' : 'Scan selected local drives'}
                    </p>
                  </div>
                </div>
                {drives.length > 0 ? (
                  <div className="drive-chips" style={{ marginTop: 10 }}>
                    {drives.map((d) => {
                      const checked = selectedDrives.includes(d.rootPath);
                      const driveTag = d.rootPath.replace(/\\+$/, '');
                      return (
                        <label key={d.rootPath} className="drive-chip">
                          <input
                            type="checkbox"
                            checked={checked}
                            onChange={(e) => {
                              setSelectedDrives((prev) =>
                                e.target.checked
                                  ? [...prev, d.rootPath]
                                  : prev.filter((x) => x !== d.rootPath),
                              );
                            }}
                          />
                          <span>
                            {driveTag} {d.label ? `(${d.label})` : ''}
                          </span>
                        </label>
                      );
                    })}
                  </div>
                ) : null}
              </div>
              <button
                type="button"
                className="btn"
                disabled={!connected || activeScans.length >= 3 || (drives.length > 0 && selectedDrives.length === 0)}
                onClick={handleLaunchFull}
              >
                {idLang ? 'Mulai pindai' : 'Start scan'}
              </button>
            </div>

            <form className="scan-mode-card" onSubmit={handleLaunchCustom}>
              <div>
                <div className="scan-mode-head">
                  <CustomFolderIcon size={20} />
                  <div>
                    <h2 className="scan-mode-title">{idLang ? 'Pemindaian khusus' : 'Custom scan'}</h2>
                    <p className="scan-mode-desc">
                      {idLang ? 'Pilih file atau folder' : 'Select files or folders'}
                    </p>
                  </div>
                </div>
                {showCustomInput || customPath.trim().length > 0 ? (
                  <div className="field" style={{ marginTop: 10 }}>
                    <label htmlFor="custom-targets">{idLang ? 'Path target' : 'Target path(s)'}</label>
                    <input
                      id="custom-targets"
                      className="input"
                      value={customPath}
                      onChange={(e) => setCustomPath(e.target.value)}
                      placeholder="C:\Users\...\Downloads"
                    />
                  </div>
                ) : null}
              </div>
              <div className="row-actions" style={{ justifyContent: 'space-between' }}>
                <div className="row-actions">
                  <button
                    type="button"
                    className="btn btn-compact"
                    disabled={!connected}
                    onClick={() => void handleBrowseCustom('files')}
                  >
                    {idLang ? 'Pilih file' : 'Select files'}
                  </button>
                  <button
                    type="button"
                    className="btn btn-compact"
                    disabled={!connected}
                    onClick={() => void handleBrowseCustom('folder')}
                  >
                    {idLang ? 'Pilih folder' : 'Select folder'}
                  </button>
                  {!showCustomInput && customPath.trim().length === 0 ? (
                    <button
                      type="button"
                      className="btn btn-compact"
                      onClick={() => setShowCustomInput(true)}
                    >
                      {idLang ? 'Tulis path' : 'Type path'}
                    </button>
                  ) : null}
                </div>
                {showCustomInput || customPath.trim().length > 0 ? (
                  <button
                    type="submit"
                    className="btn btn-compact btn-primary"
                    disabled={!connected || activeScans.length >= 3}
                  >
                    {idLang ? 'Mulai' : 'Start scan'}
                  </button>
                ) : null}
              </div>
            </form>
          </section>

          <div className="surface-panel" style={{ padding: '10px 16px' }}>
            <label className="checkbox-row">
              <input
                type="checkbox"
                checked={smartCache}
                onChange={(e) => setSmartCache(e.target.checked)}
              />
              <span>
                {idLang
                  ? 'Lewati file bersih yang tidak berubah (Smart scan cache)'
                  : 'Skip unchanged verified clean files (Smart scan cache)'}
              </span>
            </label>
          </div>

          <section className="surface-panel" aria-live="polite">
            <div className="panel-header">
              <h2 className="panel-title">{idLang ? 'Pemindaian aktif' : 'Active scans'}</h2>
              <span className="muted-note">
                {activeScans.length} {idLang ? 'pekerjaan' : activeScans.length === 1 ? 'job' : 'jobs'}
              </span>
            </div>

            {activeScans.length === 0 ? (
              <p className="muted-note">
                {idLang
                  ? 'Belum ada pemindaian berjalan. Pilih mode di atas untuk memulai, dan Anda bisa menjalankan hingga 3 pemindaian bersamaan.'
                  : 'No active scans running. Launch Quick, Full, or Custom scan above — up to 3 independent scans can run concurrently.'}
              </p>
            ) : null}

            {primaryJob ? (
              <div className="active-scan-card">
                {(() => {
                  const total = primaryJob.totalFiles ?? 0;
                  const knownTotal = total > 0;
                  const pct = knownTotal
                    ? Math.min(100, Math.round((primaryJob.scannedFiles / total) * 100))
                    : 0;
                  const elapsed =
                    primaryJob.startedAtUnixSeconds && primaryJob.startedAtUnixSeconds > 0
                      ? Math.max(0, nowSec - primaryJob.startedAtUnixSeconds)
                      : 0;
                  const eta =
                    knownTotal &&
                    primaryJob.status === 'running' &&
                    primaryJob.scannedFiles >= 5 &&
                    total > primaryJob.scannedFiles &&
                    elapsed >= 1
                      ? Math.round(
                          (elapsed / primaryJob.scannedFiles) * (total - primaryJob.scannedFiles),
                        )
                      : null;

                  return (
                    <>
                      <div className="panel-header" style={{ marginBottom: 4 }}>
                        <strong>{scanJobHeading(primaryJob, idLang)}</strong>
                        <span className="badge badge-neutral">
                          {scanStatusLabel(primaryJob.status)}
                        </span>
                      </div>
                      <div className="scan-metric-row">
                        <span className="scan-pct">
                          {knownTotal ? `${pct}%` : scanStatusLabel(primaryJob.status)}
                        </span>
                        <span className="muted-note" style={{ fontVariantNumeric: 'tabular-nums' }}>
                          {knownTotal
                            ? `${primaryJob.scannedFiles.toLocaleString()} / ${total.toLocaleString()} ${idLang ? 'file' : 'files'}`
                            : `${(primaryJob.filesDiscovered ?? 0).toLocaleString()} ${idLang ? 'ditemukan' : 'discovered'}`}
                        </span>
                      </div>
                      <div
                        className="progress-track"
                        role="progressbar"
                        aria-label={scanJobHeading(primaryJob, idLang)}
                        aria-valuemin={0}
                        aria-valuemax={100}
                        aria-valuenow={knownTotal ? pct : undefined}
                      >
                        {knownTotal ? (
                          <div className="progress-fill" style={{ width: `${pct}%` }} />
                        ) : (
                          <div className="progress-fill indeterminate" />
                        )}
                      </div>
                      <p className="muted-note" style={{ marginTop: 8 }}>
                        {primaryJob.statusDetail ?? scanStatusLabel(primaryJob.status)} ·{' '}
                        {idLang ? 'Berjalan' : 'Elapsed'}: {formatElapsedSeconds(elapsed)}
                        {eta !== null
                          ? ` · ${idLang ? 'Sisa estimasi' : 'Estimated remaining'}: ${formatElapsedSeconds(eta)}`
                          : ''}
                      </p>
                      <div className="scan-stats-grid">
                        <div>
                          <div className="scan-stat-label">{idLang ? 'File diperiksa' : 'Files checked'}</div>
                          <div className="scan-stat-val">{primaryJob.scannedFiles.toLocaleString()}</div>
                        </div>
                        <div>
                          <div className="scan-stat-label">{idLang ? 'Ancaman' : 'Threats found'}</div>
                          <div className={`scan-stat-val${primaryJob.detectedFiles > 0 ? ' threat' : ''}`}>
                            {primaryJob.detectedFiles.toLocaleString()}
                          </div>
                        </div>
                        <div>
                          <div className="scan-stat-label">{idLang ? 'Dikarantina' : 'Quarantined'}</div>
                          <div className="scan-stat-val">{(primaryJob.quarantinedFiles ?? 0).toLocaleString()}</div>
                        </div>
                      </div>
                      <div className="panel-header" style={{ marginBottom: 0 }}>
                        <span className="muted-note" style={{ maxWidth: '65%', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                          {primaryJob.currentPath ? <code>{primaryJob.currentPath}</code> : (primaryJob.targets?.join(', ') || '')}
                        </span>
                        <div className="row-actions">
                          {primaryJob.status === 'paused' ? (
                            <button
                              type="button"
                              className="btn btn-compact"
                              onClick={() => {
                                void resumeScan(primaryJob.jobId).then(onRefreshScans);
                              }}
                            >
                              {idLang ? 'Lanjutkan' : 'Resume'}
                            </button>
                          ) : (
                            <button
                              type="button"
                              className="btn btn-compact"
                              onClick={() => {
                                void pauseScan(primaryJob.jobId).then(onRefreshScans);
                              }}
                            >
                              {idLang ? 'Jeda' : 'Pause'}
                            </button>
                          )}
                          <button
                            type="button"
                            className="btn btn-compact btn-danger"
                            onClick={() => {
                              void cancelScan(primaryJob.jobId).then(onRefreshScans);
                            }}
                          >
                            {idLang ? 'Batalkan' : 'Cancel'}
                          </button>
                        </div>
                      </div>
                    </>
                  );
                })()}
              </div>
            ) : null}

            {secondaryJobs.map((job) => {
              const total = job.totalFiles ?? 0;
              const knownTotal = total > 0;
              const pct = knownTotal
                ? Math.min(100, Math.round((job.scannedFiles / total) * 100))
                : 0;
              return (
                <div key={job.jobId} className="active-scan-card compact">
                  <div className="panel-header" style={{ marginBottom: 6 }}>
                    <strong>{scanJobHeading(job, idLang)}</strong>
                    <div className="row-actions">
                      <span className="muted-note">
                        {scanStatusLabel(job.status)}{knownTotal ? ` · ${pct}%` : ''}
                      </span>
                      <button
                        type="button"
                        className="btn btn-compact"
                        onClick={() => setExpandedJobId(job.jobId)}
                      >
                        {idLang ? 'Detail' : 'Inspect'}
                      </button>
                      <button
                        type="button"
                        className="btn btn-compact btn-danger"
                        onClick={() => {
                          void cancelScan(job.jobId).then(onRefreshScans);
                        }}
                      >
                        {idLang ? 'Batal' : 'Cancel'}
                      </button>
                    </div>
                  </div>
                  <div className="progress-track">
                    {knownTotal ? (
                      <div className="progress-fill" style={{ width: `${pct}%` }} />
                    ) : (
                      <div className="progress-fill indeterminate" />
                    )}
                  </div>
                  <p className="muted-note" style={{ marginTop: 6 }}>
                    {job.scannedFiles.toLocaleString()} {idLang ? 'file diperiksa' : 'files checked'} ·{' '}
                    {job.detectedFiles.toLocaleString()} {idLang ? 'ancaman' : 'threats found'}
                  </p>
                </div>
              );
            })}
          </section>

          {displayedReport ? (
            <ScanReportView
              report={displayedReport}
              heading={activeReport ? (idLang ? 'Hasil pemindaian terbaru' : 'Latest scan result') : (idLang ? 'Pemindaian tersimpan terakhir' : 'Last saved scan')}
              onQuarantine={(p, sig) => void handleQuarantineFinding(p, sig)}
              onExport={(id) => void handleExport(id)}
            />
          ) : (
            <div className="surface-panel">
              <h2 className="panel-title">{idLang ? 'Belum ada riwayat pemindaian' : 'No scans recorded yet'}</h2>
              <p className="muted-note">
                {idLang
                  ? 'Jalankan pemindaian cepat untuk memeriksa folder Unduhan, Desktop, Startup, dan Temp.'
                  : 'Run a Quick scan to check Downloads, Desktop, Startup, and Temp folders.'}
              </p>
            </div>
          )}

          {historyEntries.length > 0 ? (
            <section className="surface-panel">
              <div className="panel-header">
                <h2 className="panel-title">{idLang ? 'Riwayat pemindaian' : 'Scan history'}</h2>
              </div>
              <div className="table-wrap">
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>{idLang ? 'Mode' : 'Mode'}</th>
                      <th>{idLang ? 'Waktu selesai' : 'Finished'}</th>
                      <th>{idLang ? 'Status' : 'Status'}</th>
                      <th>{idLang ? 'Diperiksa / Ancaman' : 'Checked / Threats'}</th>
                      <th>{idLang ? 'Laporan' : 'Report'}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {historyEntries.map((entry) => (
                      <tr key={entry.jobId}>
                        <td style={{ textTransform: 'capitalize' }}>{entry.mode}</td>
                        <td>{formatUnixTime(entry.endedAtUnixSeconds)}</td>
                        <td>{scanStatusLabel(entry.status)}</td>
                        <td>
                          {entry.scannedFiles.toLocaleString()} / {entry.detectedFiles.toLocaleString()}
                        </td>
                        <td>
                          <button
                            type="button"
                            className="btn btn-compact"
                            onClick={async () => {
                              try {
                                const rep = await getScanReport(entry.jobId);
                                if (rep) onSelectReport(rep);
                              } catch (reason) {
                                setError(readableApiError(reason, 'Unable to load report.'));
                              }
                            }}
                          >
                            {idLang ? 'Buka' : 'View'}
                          </button>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </section>
          ) : null}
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
                <h2 className="panel-title">
                  {(() => {
                    const overall = updates.overallState ?? 'neverChecked';
                    if (overall === 'upToDate' || overall === 'updateCompleted') {
                      return idLang ? 'Aplikasi & definisi sudah terkini' : "You're up to date";
                    }
                    if (overall === 'updateAvailable') {
                      return idLang ? 'Pembaruan tersedia' : 'Updates available';
                    }
                    if (overall === 'offline') {
                      return idLang ? 'Perangkat sedang luring' : "You're offline";
                    }
                    if (overall === 'checkFailed' || overall === 'updateFailed') {
                      return idLang ? 'Pemeriksaan pembaruan gagal' : 'Update check failed';
                    }
                    return idLang ? 'Siap memeriksa pembaruan' : 'Update center';
                  })()}
                </h2>
                <p className="muted-note">
                  {idLang ? 'Terakhir diperiksa' : 'Last checked'}:{' '}
                  {formatUnixTime(updates.lastCheckedUnixSeconds)}
                </p>
              </div>
              <div className="row-actions">
                <button
                  type="button"
                  className="btn"
                  disabled={checkingUpdates || updatingDefs}
                  onClick={async () => {
                    setCheckingUpdates(true);
                    setError(null);
                    setNotice(null);
                    try {
                      const next = await checkUpdates();
                      setUpdates(next);
                      setNotice(
                        next.overallState === 'upToDate'
                          ? (idLang ? `Semua saluran terkini (ShieldPlus v${next.appVersion ?? ''}).` : `You're on the latest ShieldPlus v${next.appVersion ?? ''} release.`)
                          : next.overallState === 'updateAvailable'
                            ? (idLang ? 'Tersedia pembaruan baru untuk ditinjau.' : 'A new update is available for review.')
                            : null,
                      );
                    } catch (reason) {
                      setError(readableApiError(reason, 'Unable to check for updates.'));
                    } finally {
                      setCheckingUpdates(false);
                    }
                  }}
                >
                  {checkingUpdates
                    ? (idLang ? 'Memeriksa...' : 'Checking...')
                    : (idLang ? 'Periksa pembaruan' : 'Check for updates')}
                </button>
                <button
                  type="button"
                  className="btn btn-primary"
                  disabled={checkingUpdates || updatingDefs || !updates.freshclamAvailable}
                  onClick={async () => {
                    setUpdatingDefs(true);
                    setError(null);
                    setNotice(null);
                    try {
                      const next = await runAllUpdates();
                      setUpdates(next);
                      const latestJob = next.recentJobs[0];
                      setNotice(
                        latestJob?.message ||
                          (idLang ? 'Pemeriksaan dan definisi virus selesai diperbarui.' : 'Definitions updated and verified.'),
                      );
                    } catch (reason) {
                      setError(readableApiError(reason, 'Unable to run updates.'));
                    } finally {
                      setUpdatingDefs(false);
                    }
                  }}
                >
                  {updatingDefs
                    ? (idLang ? 'Memperbarui...' : 'Updating...')
                    : (idLang ? 'Perbarui definisi' : 'Update definitions')}
                </button>
              </div>
            </div>

            <div className="update-center-rows" role="list">
              {(updates.channels ?? []).map((ch) => {
                const badge = channelStateText(ch.state, idLang);
                return (
                  <div key={ch.channel} className="update-row" role="listitem">
                    <div className="update-row-left">
                      <UpdatesIcon size={18} />
                      <div>
                        <div className="update-row-title">{ch.displayName}</div>
                        <div className="update-row-meta">
                          {ch.installedVersion
                            ? `${idLang ? 'Terpasang' : 'Installed'}: ${ch.installedVersion}`
                            : (idLang ? 'Belum terpasang' : 'Not installed')}
                          {ch.latestVersion && ch.latestVersion !== ch.installedVersion
                            ? ` → ${idLang ? 'Tersedia' : 'Available'}: ${ch.latestVersion}`
                            : ''}
                          {ch.errorMessage ? ` · ${ch.errorMessage}` : ''}
                        </div>
                      </div>
                    </div>
                    <div className="row-actions">
                      {ch.channel === 'application' && ch.state === 'updateAvailable' ? (
                        <button
                          type="button"
                          className="btn btn-compact btn-primary"
                          onClick={() => setConfirmAppChannel(ch)}
                        >
                          {idLang ? `Pasang v${ch.latestVersion ?? ''}` : `Install v${ch.latestVersion ?? ''}`}
                        </button>
                      ) : null}
                      {ch.channel === 'clamAv' && ch.state !== 'unavailable' ? (
                        <button
                          type="button"
                          className="btn btn-compact"
                          disabled={updatingDefs || !updates.freshclamAvailable}
                          onClick={async () => {
                            setUpdatingDefs(true);
                            setError(null);
                            try {
                              const next = await runFreshClamUpdate();
                              setUpdates(next);
                              setNotice(next.recentJobs[0]?.message ?? 'Virus definitions updated.');
                            } catch (reason) {
                              setError(readableApiError(reason, 'Unable to update definitions.'));
                            } finally {
                              setUpdatingDefs(false);
                            }
                          }}
                        >
                          {idLang ? 'Perbarui' : 'Update'}
                        </button>
                      ) : null}
                      <span className={badge.badgeClass}>{badge.text}</span>
                    </div>
                  </div>
                );
              })}
            </div>

            <div className="row-actions" style={{ marginTop: 12 }}>
              <button
                type="button"
                className="btn btn-compact"
                onClick={() => setShowAdvancedUpdates((v) => !v)}
              >
                {showAdvancedUpdates
                  ? (idLang ? 'Sembunyikan riwayat & impor luring' : 'Hide history & offline import')
                  : (idLang ? 'Riwayat pembaruan · Rollback · Impor luring' : 'Update history · Rollback · Offline import')}
              </button>
            </div>
          </section>

          {showAdvancedUpdates ? (
            <>
              <form
                className="surface-panel form-grid"
                onSubmit={async (e) => {
                  e.preventDefault();
                  if (!bundlePath.trim()) return;
                  setError(null);
                  try {
                    setUpdates(await importOfflineBundle(bundlePath.trim()));
                    setBundlePath('');
                    setNotice(
                      idLang
                        ? 'Bundel luring bertanda tangan berhasil diverifikasi.'
                        : 'Signed offline bundle verified and activated.',
                    );
                  } catch (reason) {
                    setError(readableApiError(reason, 'Offline bundle failed verification.'));
                  }
                }}
              >
                <div className="field">
                  <label htmlFor="offline-zip">
                    {idLang ? 'Arsip pembaruan luring bertanda tangan (.zip)' : 'Signed offline update archive (.zip)'}
                  </label>
                  <input
                    id="offline-zip"
                    className="input"
                    value={bundlePath}
                    onChange={(e) => setBundlePath(e.target.value)}
                    placeholder="C:\Updates\shieldplus-rules-v2.zip"
                  />
                </div>
                <button
                  type="button"
                  className="btn"
                  onClick={async () => {
                    try {
                      const picked = await pickOfflineBundle();
                      if (picked) setBundlePath(picked);
                    } catch (reason) {
                      setError(readableApiError(reason, 'Unable to pick offline archive.'));
                    }
                  }}
                >
                  {idLang ? 'Pilih .zip' : 'Browse .zip'}
                </button>
                <button type="submit" className="btn btn-primary">
                  {idLang ? 'Impor & verifikasi' : 'Import & verify'}
                </button>
              </form>

              <section className="surface-panel">
                <h3 className="panel-title">{idLang ? 'Generasi & Rollback' : 'Verified bundle rollback'}</h3>
                <div className="table-wrap" style={{ marginTop: 8 }}>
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
                                  setError(
                                    readableApiError(reason, 'No previous generation available for rollback.'),
                                  );
                                }
                              }}
                            >
                              {idLang ? 'Kembalikan' : 'Roll back'}
                            </button>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </section>
            </>
          ) : null}

          <dialog
            ref={appDialogRef}
            className="native-dialog"
            aria-labelledby="app-update-dialog-title"
            onCancel={(e) => {
              e.preventDefault();
              setConfirmAppChannel(null);
            }}
          >
            {confirmAppChannel ? (
              <div>
                <h2 id="app-update-dialog-title" className="panel-title">
                  {idLang ? 'Pasang pembaruan ShieldPlus' : 'Install ShieldPlus update'}
                </h2>
                <p className="muted-note" style={{ marginTop: 8 }}>
                  {confirmAppChannel.installedVersion ?? ''} → {confirmAppChannel.latestVersion ?? ''}
                  {confirmAppChannel.availableSizeBytes
                    ? ` (${formatBytes(confirmAppChannel.availableSizeBytes)})`
                    : ''}
                </p>
                <p className="muted-note" style={{ marginTop: 8 }}>
                  {idLang
                    ? 'Pemasang akan diunduh melalui HTTPS, diverifikasi dengan SHA-256 resmi, lalu dijalankan secara interaktif.'
                    : 'The official Windows setup .exe is downloaded over HTTPS, verified against SHA256SUMS.txt, and launched for installation.'}
                </p>
                {confirmAppChannel.releaseNotes ? (
                  <p className="muted-note" style={{ marginTop: 8, maxHeight: 120, overflowY: 'auto' }}>
                    {confirmAppChannel.releaseNotes}
                  </p>
                ) : null}
                <div className="row-actions" style={{ marginTop: 16, justifyContent: 'flex-end' }}>
                  <button
                    type="button"
                    className="btn"
                    disabled={installingApp}
                    onClick={() => setConfirmAppChannel(null)}
                  >
                    {idLang ? 'Batal' : 'Cancel'}
                  </button>
                  <button
                    type="button"
                    className="btn btn-primary"
                    disabled={installingApp || !confirmAppChannel.latestVersion}
                    onClick={async () => {
                      const ver = confirmAppChannel.latestVersion;
                      if (!ver) return;
                      setInstallingApp(true);
                      setError(null);
                      try {
                        const res = await installAppUpdate(ver, true);
                        setConfirmAppChannel(null);
                        setNotice(res.note);
                      } catch (reason) {
                        setError(readableApiError(reason, 'Installer verification failed.'));
                        setConfirmAppChannel(null);
                      } finally {
                        setInstallingApp(false);
                      }
                    }}
                  >
                    {installingApp
                      ? (idLang ? 'Mengunduh & memverifikasi...' : 'Downloading & verifying...')
                      : (idLang ? 'Unduh & pasang' : 'Download & install')}
                  </button>
                </div>
              </div>
            ) : null}
          </dialog>
        </>
      ) : null}
    </div>
  );
}
