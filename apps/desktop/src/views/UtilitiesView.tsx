import { useCallback, useEffect, useRef, useState } from 'react';
import {
  analyzeStorage,
  checkWindowsUpdates,
  emptyRecycleBin,
  executeCleanup,
  executeShred,
  getHardwareMetrics,
  listDrivers,
  listInstalledSoftware,
  listStartupItems,
  previewCleanupWithOptions,
  previewShred,
  readableApiError,
  setStartupItemEnabled,
  type CleanupOutcome,
  type CleanupPreview,
  type DriverInventoryItem,
  type HardwareMetrics,
  type RecycleBinOutcome,
  type ShredOutcome,
  type ShredPreview,
  type SoftwareInventoryItem,
  type StartupItem,
  type StorageAnalysis,
  type WindowsUpdateReport,
} from '../api';
import { NavIcon } from '../components/Icons';
import { formatBytes } from './format';

function cleanupCategoryLabel(category: string, idLang: boolean): string {
  switch (category) {
    case 'userTemp':
      return idLang ? 'File sementara' : 'Temporary files';
    case 'browserCache':
      return idLang ? 'Cache peramban (Edge / Chrome)' : 'Browser cache';
    case 'appCrashDumps':
      return idLang ? 'Laporan crash' : 'Crash reports';
    default:
      return category;
  }
}

export function UtilitiesView({
  connected,
  activeTab,
  language = 'en',
  onTabChange,
}: {
  connected: boolean;
  activeTab?: string;
  language?: 'en' | 'id';
  onTabChange: (tab: string) => void;
}) {
  const idLang = language === 'id';
  const tab = activeTab ?? 'cleanup';
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const [cleanupPreview, setCleanupPreview] = useState<CleanupPreview | null>(null);
  const [selectedCleanIds, setSelectedCleanIds] = useState<string[]>([]);
  const [cleanupOutcome, setCleanupOutcome] = useState<CleanupOutcome | null>(null);
  const [includeBrowserCache, setIncludeBrowserCache] = useState(true);
  const [includeRecycleBin, setIncludeRecycleBin] = useState(true);
  const [cleanRecycleSelected, setCleanRecycleSelected] = useState(true);
  const [confirmCleanupOpen, setConfirmCleanupOpen] = useState(false);
  const [recycleOutcome, setRecycleOutcome] = useState<RecycleBinOutcome | null>(null);
  const cleanupDialogRef = useRef<HTMLDialogElement | null>(null);

  useEffect(() => {
    const dlg = cleanupDialogRef.current;
    if (!dlg) return;
    if (confirmCleanupOpen && !dlg.open) dlg.showModal();
    else if (!confirmCleanupOpen && dlg.open) dlg.close();
  }, [confirmCleanupOpen]);

  const [storageRoot, setStorageRoot] = useState('');
  const [storageData, setStorageData] = useState<StorageAnalysis | null>(null);
  const [startup, setStartup] = useState<StartupItem[]>([]);
  const [hwMetrics, setHwMetrics] = useState<HardwareMetrics | null>(null);
  const [softwareList, setSoftwareList] = useState<SoftwareInventoryItem[]>([]);
  const [softwareFilter, setSoftwareFilter] = useState('');

  const [shredPaths, setShredPaths] = useState('');
  const [shredPrev, setShredPrev] = useState<ShredPreview | null>(null);
  const [shredConfirm, setShredConfirm] = useState(false);
  const [shredOutcome, setShredOutcome] = useState<ShredOutcome | null>(null);

  const [wuReport, setWuReport] = useState<WindowsUpdateReport | null>(null);
  const [drivers, setDrivers] = useState<DriverInventoryItem[]>([]);

  const loadTab = useCallback(async () => {
    if (!connected) return;
    setError(null);
    setBusy(true);
    try {
      if (tab === 'startup') {
        setStartup(await listStartupItems());
      } else if (tab === 'storage' && !storageData) {
        setStorageData(await analyzeStorage(null));
      } else if (tab === 'updates' && drivers.length === 0) {
        setDrivers(await listDrivers());
      } else if (tab === 'hardware') {
        const [hw, sw] = await Promise.all([
          getHardwareMetrics(),
          softwareList.length > 0 ? Promise.resolve(softwareList) : listInstalledSoftware(),
        ]);
        setHwMetrics(hw);
        setSoftwareList(sw);
      }
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to load utility data.'));
    } finally {
      setBusy(false);
    }
  }, [connected, tab, storageData, drivers.length, softwareList]);

  useEffect(() => {
    if (!connected) return;
    let cancelled = false;
    if (tab === 'startup') {
      void listStartupItems()
        .then((res) => { if (!cancelled) setStartup(res); })
        .catch((r: unknown) => { if (!cancelled) setError(readableApiError(r, 'Unable to list startup items.')); });
    } else if (tab === 'hardware') {
      void Promise.all([getHardwareMetrics(), listInstalledSoftware()])
        .then(([hw, sw]) => {
          if (!cancelled) {
            setHwMetrics(hw);
            setSoftwareList(sw);
          }
        })
        .catch((r: unknown) => { if (!cancelled) setError(readableApiError(r, 'Unable to load hardware & software telemetry.')); });
    } else if (tab === 'storage' && !storageData) {
      void analyzeStorage(null)
        .then((res) => { if (!cancelled) setStorageData(res); })
        .catch((r: unknown) => { if (!cancelled) setError(readableApiError(r, 'Unable to analyze storage.')); });
    } else if (tab === 'updates' && drivers.length === 0) {
      void listDrivers()
        .then((res) => { if (!cancelled) setDrivers(res); })
        .catch((r: unknown) => { if (!cancelled) setError(readableApiError(r, 'Unable to list drivers.')); });
    }
    return () => {
      cancelled = true;
    };
  }, [connected, tab, storageData, drivers.length]);

  if (!connected) {
    return (
      <div className="surface-panel">
        <h2 className="panel-title">
          {idLang ? 'Diperlukan koneksi layanan' : 'Service connection required'}
        </h2>
        <p className="muted-note">
          {idLang
            ? 'Mulai layanan ShieldPlus dari Dashboard untuk analisis pembersihan, penyimpanan, startup, penghancur file, dan pembaruan Windows.'
            : 'Start the ShieldPlus service from Dashboard to analyze cleanup, inspect storage, manage startup apps, shred files, and check Windows Updates.'}
        </p>
      </div>
    );
  }

  return (
    <div>
      <div className="tab-strip" role="tablist" aria-label="Utilities sections">
        {[
          ['cleanup', 'Cleanup'],
          ['storage', 'Storage'],
          ['hardware', 'Hardware & Software'],
          ['startup', 'Startup'],
          ['shredder', 'File shredder'],
          ['updates', 'Windows Update & Drivers'],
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

      {error ? <div className="inline-alert error" role="alert">{error}</div> : null}

      {tab === 'cleanup' ? (
        <section className="surface-panel">
          <div className="panel-header">
            <div>
              <h2 className="panel-title">{idLang ? 'Pembersihan sistem' : 'Cleanup'}</h2>
              <p className="muted-note">
                {idLang
                  ? 'Kosongkan ruang penyimpanan dengan menghapus file sementara, cache peramban aman, dan laporan crash.'
                  : 'Free up storage by removing unnecessary temporary files, safe browser cache, and crash reports.'}
              </p>
            </div>
            {!cleanupPreview && !cleanupOutcome ? (
              <button
                type="button"
                className="btn btn-primary"
                disabled={busy || !connected}
                onClick={async () => {
                  setBusy(true);
                  setError(null);
                  setCleanupOutcome(null);
                  setRecycleOutcome(null);
                  try {
                    const prev = await previewCleanupWithOptions({
                      includeRecycleBin,
                      includeBrowserCache,
                    });
                    setCleanupPreview(prev);
                    setSelectedCleanIds(prev.candidates.map((c) => c.id));
                    setCleanRecycleSelected((prev.recycleBin?.itemCount ?? 0) > 0);
                  } catch (reason) {
                    setError(readableApiError(reason, 'Cleanup analysis failed.'));
                  } finally {
                    setBusy(false);
                  }
                }}
              >
                {busy
                  ? (idLang ? 'Menganalisis...' : 'Analyzing...')
                  : (idLang ? 'Analisis sistem' : 'Analyze system')}
              </button>
            ) : null}
          </div>

          <div className="row-actions" style={{ marginBottom: 10 }}>
            <label className="check-row">
              <input
                type="checkbox"
                checked={includeBrowserCache}
                onChange={(e) => setIncludeBrowserCache(e.target.checked)}
              />
              <span>
                {idLang
                  ? 'Sertakan cache HTTP Edge/Chrome (kata sandi & cookie tetap aman)'
                  : 'Include Edge/Chrome HTTP cache (passwords & cookies untouched)'}
              </span>
            </label>
            <label className="check-row">
              <input
                type="checkbox"
                checked={includeRecycleBin}
                onChange={(e) => setIncludeRecycleBin(e.target.checked)}
              />
              <span>{idLang ? 'Sertakan Windows Recycle Bin' : 'Include Windows Recycle Bin'}</span>
            </label>
          </div>

          {cleanupPreview ? (
            (() => {
              const selectedFilesBytes = cleanupPreview.candidates
                .filter((c) => selectedCleanIds.includes(c.id))
                .reduce((acc, c) => acc + c.sizeBytes, 0);
              const recycleBytes =
                cleanRecycleSelected && cleanupPreview.recycleBin
                  ? cleanupPreview.recycleBin.totalBytes
                  : 0;
              const selectedTotalBytes = selectedFilesBytes + recycleBytes;
              return (
                <>
                  <div className="cleanup-hero">
                    <div>
                      <div className="muted-note">
                        {idLang ? 'Ruang tersedia untuk dibersihkan' : 'Space available to clean'}
                      </div>
                      <div className="cleanup-hero-value">{formatBytes(selectedTotalBytes)}</div>
                    </div>
                    <NavIcon id="utilities" size={26} />
                  </div>

                  <div className="update-center-rows" role="list">
                    {cleanupPreview.candidates.map((c) => {
                      const checked = selectedCleanIds.includes(c.id);
                      return (
                        <label key={c.id} className="update-row" style={{ cursor: 'pointer' }}>
                          <span className="update-row-left" style={{ alignItems: 'center' }}>
                            <input
                              type="checkbox"
                              checked={checked}
                              onChange={(e) => {
                                setSelectedCleanIds((prev) =>
                                  e.target.checked
                                    ? [...prev, c.id]
                                    : prev.filter((x) => x !== c.id),
                                );
                              }}
                            />
                            <div>
                              <div className="update-row-title">
                                {cleanupCategoryLabel(c.category, idLang)}
                              </div>
                              <div className="update-row-meta">
                                {c.fileCount.toLocaleString()} {idLang ? 'file' : 'files'} · <code>{c.path}</code>
                              </div>
                            </div>
                          </span>
                          <strong>{formatBytes(c.sizeBytes)}</strong>
                        </label>
                      );
                    })}

                    {cleanupPreview.recycleBin ? (
                      <label className="update-row" style={{ cursor: 'pointer' }}>
                        <span className="update-row-left" style={{ alignItems: 'center' }}>
                          <input
                            type="checkbox"
                            checked={cleanRecycleSelected && cleanupPreview.recycleBin.itemCount > 0}
                            disabled={cleanupPreview.recycleBin.itemCount === 0}
                            onChange={(e) => setCleanRecycleSelected(e.target.checked)}
                          />
                          <div>
                            <div className="update-row-title">Recycle Bin</div>
                            <div className="update-row-meta">
                              {cleanupPreview.recycleBin.itemCount.toLocaleString()}{' '}
                              {idLang ? 'item' : 'item(s)'}
                              {cleanupPreview.recycleBin.error
                                ? ` · ${cleanupPreview.recycleBin.error}`
                                : ''}
                            </div>
                          </div>
                        </span>
                        <strong>{formatBytes(cleanupPreview.recycleBin.totalBytes)}</strong>
                      </label>
                    ) : null}
                  </div>

                  {cleanupPreview.skippedCount > 0 ? (
                    <p className="muted-note" style={{ marginTop: 8 }}>
                      {cleanupPreview.skippedCount}{' '}
                      {idLang
                        ? 'item aktif atau baru saja dipakai tetap dijaga agar aman.'
                        : 'active or recently modified items kept untouched for safety.'}
                    </p>
                  ) : null}

                  <div className="cleanup-split-actions">
                    <button
                      type="button"
                      className="btn"
                      disabled={busy}
                      onClick={async () => {
                        setBusy(true);
                        setError(null);
                        try {
                          const prev = await previewCleanupWithOptions({
                            includeRecycleBin,
                            includeBrowserCache,
                          });
                          setCleanupPreview(prev);
                          setSelectedCleanIds(prev.candidates.map((c) => c.id));
                          setCleanRecycleSelected((prev.recycleBin?.itemCount ?? 0) > 0);
                        } catch (reason) {
                          setError(readableApiError(reason, 'Re-analysis failed.'));
                        } finally {
                          setBusy(false);
                        }
                      }}
                    >
                      {busy
                        ? (idLang ? 'Menganalisis...' : 'Analyzing...')
                        : (idLang ? 'Analisis ulang' : 'Analyze again')}
                    </button>
                    <button
                      type="button"
                      className="btn btn-primary"
                      disabled={
                        busy ||
                        (selectedCleanIds.length === 0 &&
                          !(cleanRecycleSelected && (cleanupPreview.recycleBin?.itemCount ?? 0) > 0))
                      }
                      onClick={() => setConfirmCleanupOpen(true)}
                    >
                      {busy
                        ? (idLang ? 'Membersihkan...' : 'Cleaning...')
                        : (idLang
                            ? `Bersihkan ${formatBytes(selectedTotalBytes)}`
                            : `Clean ${formatBytes(selectedTotalBytes)}`)}
                    </button>
                  </div>
                </>
              );
            })()
          ) : null}

          {cleanupOutcome || recycleOutcome ? (
            <div className="surface-panel" style={{ marginTop: 12, padding: 14 }}>
              <h3 className="panel-title">
                {(cleanupOutcome?.skippedFiles ?? 0) > 0 || (cleanupOutcome?.failedFiles ?? 0) > 0
                  ? (idLang ? 'Pembersihan selesai dengan peringatan' : 'Cleanup completed with warnings')
                  : (idLang ? 'Pembersihan selesai' : 'Cleanup completed')}
              </h3>
              <p className="muted-note" style={{ marginTop: 6 }}>
                {idLang ? 'Ruang dibebaskan' : 'Freed'}:{' '}
                <strong>
                  {formatBytes((cleanupOutcome?.freedBytes ?? 0) + (recycleOutcome?.freedBytes ?? 0))}
                </strong>
                {' · '}
                {(cleanupOutcome?.deletedFiles ?? 0) + (recycleOutcome?.deletedItems ?? 0)}{' '}
                {idLang ? 'item dihapus' : 'removed'}
                {(cleanupOutcome?.lockedFiles ?? 0) > 0
                  ? ` · ${cleanupOutcome?.lockedFiles} locked`
                  : ''}
                {cleanupOutcome?.durationMs !== undefined ? ` · ${cleanupOutcome.durationMs}ms` : ''}
              </p>
              {recycleOutcome?.note ? <p className="muted-note">{recycleOutcome.note}</p> : null}
              <div className="row-actions" style={{ marginTop: 10 }}>
                <button
                  type="button"
                  className="btn"
                  disabled={busy}
                  onClick={async () => {
                    setBusy(true);
                    setError(null);
                    setCleanupOutcome(null);
                    setRecycleOutcome(null);
                    try {
                      const prev = await previewCleanupWithOptions({
                        includeRecycleBin,
                        includeBrowserCache,
                      });
                      setCleanupPreview(prev);
                      setSelectedCleanIds(prev.candidates.map((c) => c.id));
                      setCleanRecycleSelected((prev.recycleBin?.itemCount ?? 0) > 0);
                    } catch (reason) {
                      setError(readableApiError(reason, 'Cleanup analysis failed.'));
                    } finally {
                      setBusy(false);
                    }
                  }}
                >
                  {idLang ? 'Analisis ulang' : 'Analyze again'}
                </button>
              </div>
            </div>
          ) : null}

          <dialog
            ref={cleanupDialogRef}
            className="native-dialog"
            aria-labelledby="cleanup-confirm-title"
            onCancel={(e) => {
              e.preventDefault();
              setConfirmCleanupOpen(false);
            }}
          >
            <h2 id="cleanup-confirm-title" className="panel-title">
              {idLang ? 'Konfirmasi pembersihan permanen' : 'Confirm permanent cleanup'}
            </h2>
            <p className="muted-note" style={{ marginTop: 8 }}>
              {idLang
                ? 'File pada kategori terpilih akan dihapus permanen setelah diverifikasi tidak berubah.'
                : 'Selected categories and Recycle Bin items (if checked) will be permanently deleted after TOCTOU safety checks.'}
            </p>
            <div className="row-actions" style={{ marginTop: 16, justifyContent: 'flex-end' }}>
              <button
                type="button"
                className="btn"
                disabled={busy}
                onClick={() => setConfirmCleanupOpen(false)}
              >
                {idLang ? 'Batal' : 'Cancel'}
              </button>
              <button
                type="button"
                className="btn btn-primary"
                disabled={busy || !cleanupPreview}
                onClick={async () => {
                  if (!cleanupPreview) return;
                  setConfirmCleanupOpen(false);
                  setBusy(true);
                  setError(null);
                  try {
                    if (selectedCleanIds.length > 0) {
                      setCleanupOutcome(
                        await executeCleanup(cleanupPreview.previewId, selectedCleanIds),
                      );
                    }
                    if (
                      cleanRecycleSelected &&
                      (cleanupPreview.recycleBin?.itemCount ?? 0) > 0
                    ) {
                      setRecycleOutcome(await emptyRecycleBin(true));
                    }
                    setCleanupPreview(null);
                  } catch (reason) {
                    setError(readableApiError(reason, 'Cleanup execution failed.'));
                  } finally {
                    setBusy(false);
                  }
                }}
              >
                {idLang ? 'Ya, bersihkan sekarang' : 'Confirm & clean'}
              </button>
            </div>
          </dialog>
        </section>
      ) : null}

      {tab === 'storage' ? (
        <section className="surface-panel">
          <form
            className="form-grid"
            style={{ marginBottom: 14 }}
            onSubmit={async (e) => {
              e.preventDefault();
              setBusy(true);
              setError(null);
              try {
                setStorageData(await analyzeStorage(storageRoot.trim() || null));
              } catch (reason) {
                setError(readableApiError(reason, 'Storage analysis failed.'));
              } finally {
                setBusy(false);
              }
            }}
          >
            <div className="field">
              <label htmlFor="storage-root">Folder to inspect (blank for home directory)</label>
              <input
                id="storage-root"
                className="input"
                value={storageRoot}
                onChange={(e) => setStorageRoot(e.target.value)}
                placeholder="C:\Users\..."
              />
            </div>
            <button type="submit" className="btn btn-primary" disabled={busy}>
              Analyze storage
            </button>
          </form>

          {storageData ? (
            <>
              <p className="muted-note">
                <code>{storageData.rootPath}</code> · Free: {formatBytes(storageData.freeBytes)} of {formatBytes(storageData.totalBytes)} · Hidden items: {storageData.hiddenCount ?? 0} · Access denied: {storageData.accessDeniedCount ?? 0} · Skipped links: {storageData.skippedReparseCount ?? 0}
              </p>
              <div className="table-wrap" style={{ marginTop: 10 }}>
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>Item</th>
                      <th>Type</th>
                      <th>Items</th>
                      <th>Measured size</th>
                    </tr>
                  </thead>
                  <tbody>
                    {storageData.topEntries.map((entry) => (
                      <tr key={entry.path}>
                        <td>
                          <strong>{entry.name}</strong>{' '}
                          {entry.isHidden ? <span className="badge badge-neutral">Hidden</span> : null}
                        </td>
                        <td>{entry.isDir ? 'Folder' : 'File'}</td>
                        <td>{entry.itemCount}</td>
                        <td>{formatBytes(entry.sizeBytes)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </>
          ) : null}
        </section>
      ) : null}

      {tab === 'startup' ? (
        <section className="surface-panel">
          <div className="panel-header">
            <h2 className="panel-title">Windows startup programs</h2>
            <button type="button" className="btn btn-compact" onClick={() => void loadTab()}>
              Refresh
            </button>
          </div>
          {startup.length === 0 ? (
            <p className="muted-note">No Windows Run startup items found.</p>
          ) : (
            <div className="table-wrap">
              <table className="data-table">
                <thead>
                  <tr>
                    <th>Program</th>
                    <th>Location</th>
                    <th>Command</th>
                    <th>Status</th>
                    <th>Action</th>
                  </tr>
                </thead>
                <tbody>
                  {startup.map((item) => (
                    <tr key={item.id}>
                      <td>
                        <strong>{item.name}</strong>{' '}
                        {item.impactHint ? <span className="badge badge-neutral">{item.impactHint} impact</span> : null}
                      </td>
                      <td>{item.location}</td>
                      <td><code>{item.command}</code></td>
                      <td>
                        <span className={item.enabled ? 'badge badge-healthy' : 'badge badge-neutral'}>
                          {item.enabled ? 'Enabled' : 'Disabled'}
                        </span>
                      </td>
                      <td>
                        <button
                          type="button"
                          className="btn btn-compact"
                          onClick={async () => {
                            setError(null);
                            try {
                              setStartup(await setStartupItemEnabled(item.id, !item.enabled));
                            } catch (reason) {
                              setError(readableApiError(reason, 'Unable to change startup entry.'));
                            }
                          }}
                        >
                          {item.enabled ? 'Disable' : 'Enable'}
                        </button>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </section>
      ) : null}

      {tab === 'shredder' ? (
        <section className="surface-panel">
          <h2 className="panel-title">File shredder</h2>
          <p className="muted-note">
            Checks storage hardware before deletion. Solid-state drives (SSDs) use wear-leveling, so permanent erasure of remapped blocks cannot be guaranteed.
          </p>
          <form
            className="form-grid"
            style={{ marginTop: 12 }}
            onSubmit={async (e) => {
              e.preventDefault();
              setError(null);
              setShredOutcome(null);
              setShredConfirm(false);
              const paths = shredPaths.split(';').map((s) => s.trim()).filter(Boolean);
              try {
                setShredPrev(await previewShred(paths));
              } catch (reason) {
                setError(readableApiError(reason, 'Unable to inspect files for shredding.'));
              }
            }}
          >
            <div className="field">
              <label htmlFor="shred-paths">File path(s), separated by semicolons</label>
              <input
                id="shred-paths"
                className="input"
                value={shredPaths}
                onChange={(e) => setShredPaths(e.target.value)}
                placeholder="C:\Users\...\Documents\old-export.csv"
              />
            </div>
            <button type="submit" className="btn btn-primary">Inspect files</button>
          </form>

          {shredPrev ? (
            <div style={{ marginTop: 14 }}>
              <div className="table-wrap">
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>Path</th>
                      <th>Media</th>
                      <th>Size</th>
                      <th>Notice</th>
                    </tr>
                  </thead>
                  <tbody>
                    {shredPrev.items.map((item) => (
                      <tr key={item.path}>
                        <td><code>{item.path}</code></td>
                        <td>{item.mediaKind.toUpperCase()}</td>
                        <td>{formatBytes(item.sizeBytes)}</td>
                        <td>{item.warning}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
              <label className="checkbox-row" style={{ marginTop: 10 }}>
                <input
                  type="checkbox"
                  checked={shredConfirm}
                  onChange={(e) => setShredConfirm(e.target.checked)}
                />
                <span>I understand deleted files cannot be recovered.</span>
              </label>
              <button
                type="button"
                className="btn btn-danger"
                style={{ marginTop: 8 }}
                disabled={!shredConfirm}
                onClick={async () => {
                  setError(null);
                  try {
                    setShredOutcome(await executeShred(shredPrev.previewId, true));
                    setShredPrev(null);
                  } catch (reason) {
                    setError(readableApiError(reason, 'File deletion failed.'));
                  }
                }}
              >
                Overwrite &amp; delete files
              </button>
            </div>
          ) : null}

          {shredOutcome ? (
            <div className="inline-alert info" style={{ marginTop: 12 }}>
              Processed {shredOutcome.shreddedFiles} file(s), failed {shredOutcome.failedFiles}.{' '}
              {shredOutcome.messages.join(' ')}
            </div>
          ) : null}
        </section>
      ) : null}

      {tab === 'updates' ? (
        <>
          <section className="surface-panel">
            <div className="panel-header">
              <div>
                <h2 className="panel-title">Windows Update status</h2>
                <p className="muted-note">Queries the official Windows Update Agent for applicable updates without modifying update settings.</p>
              </div>
              <button
                type="button"
                className="btn btn-primary"
                disabled={busy}
                onClick={async () => {
                  setBusy(true);
                  setError(null);
                  try {
                    setWuReport(await checkWindowsUpdates());
                  } catch (reason) {
                    setError(readableApiError(reason, 'Windows Update query failed.'));
                  } finally {
                    setBusy(false);
                  }
                }}
              >
                {busy ? 'Checking...' : 'Check Windows Update'}
              </button>
            </div>
            {wuReport ? (
              wuReport.error ? (
                <div className="inline-alert info">{wuReport.error}</div>
              ) : wuReport.updates.length === 0 ? (
                <p className="muted-note">
                  No pending updates reported ({wuReport.rebootPending ? 'reboot pending' : 'no reboot pending'}).
                </p>
              ) : (
                <div className="table-wrap">
                  <table className="data-table">
                    <thead>
                      <tr>
                        <th>Update</th>
                        <th>KB</th>
                        <th>Downloaded</th>
                        <th>Reboot needed</th>
                      </tr>
                    </thead>
                    <tbody>
                      {wuReport.updates.map((u) => (
                        <tr key={u.id}>
                          <td>{u.title}</td>
                          <td>{u.kb ?? '—'}</td>
                          <td>{u.downloaded ? 'Yes' : 'No'}</td>
                          <td>{u.rebootRequired ? 'Yes' : 'No'}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )
            ) : null}
          </section>

          <section className="surface-panel">
            <div className="panel-header">
              <div>
                <h2 className="panel-title">Installed device drivers</h2>
                <p className="muted-note">Read-only SetupAPI inventory; official updates arrive via Windows Update or OEM packages.</p>
              </div>
              <button type="button" className="btn btn-compact" onClick={() => void loadTab()}>
                Refresh
              </button>
            </div>
            <div className="table-wrap">
              <table className="data-table">
                <thead>
                  <tr>
                    <th>Device</th>
                    <th>Provider</th>
                    <th>Version</th>
                    <th>Date</th>
                  </tr>
                </thead>
                <tbody>
                  {drivers.slice(0, 60).map((d, idx) => (
                    <tr key={`${d.deviceName}-${idx}`}>
                      <td>{d.deviceName}</td>
                      <td>{d.provider || d.manufacturer}</td>
                      <td>{d.driverVersion}</td>
                      <td>{d.driverDate ?? '—'}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </section>
        </>
      ) : null}

      {tab === 'hardware' ? (
        <>
          <section className="surface-panel">
            <div className="panel-header">
              <div>
                <h2 className="panel-title">Hardware Telemetry (Read-Only Win32 &amp; DXGI)</h2>
                <p className="muted-note">
                  {hwMetrics?.tempNote ?? 'Live CPU, memory, DXGI graphics, and fixed disk metrics.'}
                </p>
              </div>
              <button type="button" className="btn btn-compact" disabled={busy} onClick={() => void loadTab()}>
                Refresh
              </button>
            </div>
            {hwMetrics ? (
              <>
                <div className="kv-list" style={{ marginBottom: 14 }}>
                  <div className="kv-key">CPU utilization</div>
                  <div className="kv-val">{hwMetrics.cpuUsagePercent != null ? `${hwMetrics.cpuUsagePercent}%` : 'Unknown'}</div>
                  <div className="kv-key">Memory (RAM)</div>
                  <div className="kv-val">
                    {hwMetrics.memoryUsedPercent}% used ({formatBytes(hwMetrics.memoryAvailableBytes)} free of {formatBytes(hwMetrics.memoryTotalBytes)})
                    <div className="meter-track" aria-hidden="true">
                      <div className="meter-fill" style={{ width: `${hwMetrics.memoryUsedPercent}%` }} />
                    </div>
                  </div>
                  <div className="kv-key">Graphics adapter</div>
                  <div className="kv-val">
                    {hwMetrics.gpuName ?? 'Unknown'}
                    {hwMetrics.gpuVramBytes ? ` (${formatBytes(hwMetrics.gpuVramBytes)} VRAM)` : ''}
                  </div>
                  <div className="kv-key">Thermal sensors</div>
                  <div className="kv-val">
                    <span className="badge badge-neutral">{hwMetrics.tempStatus}</span>{' '}
                    {hwMetrics.cpuTempCelsius != null ? `${hwMetrics.cpuTempCelsius} °C` : 'No kernel driver bundled'}
                  </div>
                </div>
                <div className="table-wrap">
                  <table className="data-table">
                    <thead>
                      <tr>
                        <th>Drive</th>
                        <th>Media</th>
                        <th>Free</th>
                        <th>Total</th>
                        <th>Used</th>
                      </tr>
                    </thead>
                    <tbody>
                      {hwMetrics.disks.map((d) => (
                        <tr key={d.driveLetter}>
                          <td><strong>{d.driveLetter}</strong></td>
                          <td>{d.mediaKind.toUpperCase()}</td>
                          <td>{formatBytes(d.freeBytes)}</td>
                          <td>{formatBytes(d.totalBytes)}</td>
                          <td>{d.usedPercent}%</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </>
            ) : null}
          </section>

          <section className="surface-panel">
            <div className="panel-header">
              <h2 className="panel-title">Installed Software Inventory ({softwareList.length})</h2>
              <input
                aria-label="Filter installed software"
                className="input"
                style={{ maxWidth: 260 }}
                value={softwareFilter}
                onChange={(e) => setSoftwareFilter(e.target.value)}
                placeholder="Filter app or publisher..."
              />
            </div>
            <div className="table-wrap">
              <table className="data-table">
                <thead>
                  <tr>
                    <th>Application</th>
                    <th>Publisher</th>
                    <th>Version</th>
                    <th>Source</th>
                  </tr>
                </thead>
                <tbody>
                  {softwareList
                    .filter((s) => {
                      const q = softwareFilter.trim().toLowerCase();
                      if (!q) return true;
                      return (
                        s.name.toLowerCase().includes(q) ||
                        (s.publisher ?? '').toLowerCase().includes(q)
                      );
                    })
                    .slice(0, 80)
                    .map((s, idx) => (
                      <tr key={`${s.name}-${s.sourceHive}-${idx}`}>
                        <td><strong>{s.name}</strong></td>
                        <td>{s.publisher ?? 'Unknown'}</td>
                        <td>{s.version ?? '—'}</td>
                        <td>{s.sourceHive}</td>
                      </tr>
                    ))}
                </tbody>
              </table>
            </div>
          </section>
        </>
      ) : null}
    </div>
  );
}
