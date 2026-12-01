import { useCallback, useEffect, useState } from 'react';
import { isTauri } from '@tauri-apps/api/core';
import {
  analyzeStorage,
  checkWindowsUpdates,
  executeCleanup,
  executeShred,
  listDrivers,
  listStartupItems,
  previewCleanup,
  previewShred,
  readableApiError,
  setStartupItemEnabled,
  type CleanupOutcome,
  type CleanupPreview,
  type DriverInventoryItem,
  type ShredOutcome,
  type ShredPreview,
  type StartupItem,
  type StorageAnalysis,
  type WindowsUpdateReport,
} from '../api';
import { formatBytes } from './format';
import { DeviceInspection } from './DeviceInspection';

export function UtilitiesView({
  connected,
  activeTab,
  onTabChange,
}: {
  connected: boolean;
  activeTab?: string;
  onTabChange: (tab: string) => void;
}) {
  const tab = activeTab ?? 'cleanup';
  const deviceAvailable = isTauri();
  const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const [cleanupPreview, setCleanupPreview] = useState<CleanupPreview | null>(null);
  const [selectedCleanIds, setSelectedCleanIds] = useState<string[]>([]);
  const [cleanupOutcome, setCleanupOutcome] = useState<CleanupOutcome | null>(null);

  const [storageRoot, setStorageRoot] = useState('');
  const [storageData, setStorageData] = useState<StorageAnalysis | null>(null);
  const [startup, setStartup] = useState<StartupItem[]>([]);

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
      }
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to load utility data.'));
    } finally {
      setBusy(false);
    }
  }, [connected, tab, storageData, drivers.length]);

  useEffect(() => {
    if (!connected) return;
    let cancelled = false;
    if (tab === 'startup') {
      void listStartupItems()
        .then((res) => { if (!cancelled) setStartup(res); })
        .catch((r: unknown) => { if (!cancelled) setError(readableApiError(r, 'Unable to list startup items.')); });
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

  if (!connected && !(deviceAvailable && tab === 'device')) {
    return (
      <div className="surface-panel">
        <h2 className="panel-title">Service connection required</h2>
        <p className="muted-note">
          Start the ShieldPlus service from Dashboard to use cleanup preview, storage analysis, startup control, file shredder, and Windows Update checks.
        </p>
        {deviceAvailable ? <button type="button" className="btn" onClick={() => onTabChange('device')}>Open device inspection</button> : null}
      </div>
    );
  }

  return (
    <div>
      <div className="tab-strip" role="tablist" aria-label="Utilities sections">
        {[
          ['cleanup', 'Cleanup'],
          ['storage', 'Storage'],
          ['startup', 'Startup'],
          ['shredder', 'File shredder'],
          ['updates', 'Windows Update & Drivers'],
          ...(deviceAvailable ? [['device', 'Device']] : []),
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
      {deviceAvailable && tab === 'device' ? <DeviceInspection /> : null}

      {tab === 'cleanup' ? (
        <section className="surface-panel">
          <div className="panel-header">
            <div>
              <h2 className="panel-title">Safe temporary file cleanup</h2>
              <p className="muted-note">Previews allowlisted user temporary folders and crash dumps before removal. Never edits the Windows Registry.</p>
            </div>
            <button
              type="button"
              className="btn btn-primary"
              disabled={busy}
              onClick={async () => {
                setBusy(true);
                setError(null);
                setCleanupOutcome(null);
                try {
                  const prev = await previewCleanup();
                  setCleanupPreview(prev);
                  setSelectedCleanIds(prev.candidates.map((c) => c.id));
                } catch (reason) {
                  setError(readableApiError(reason, 'Cleanup preview failed.'));
                } finally {
                  setBusy(false);
                }
              }}
            >
              {busy ? 'Scanning...' : 'Preview temporary files'}
            </button>
          </div>

          {cleanupPreview ? (
            <>
              <p className="muted-note">
                Found {formatBytes(cleanupPreview.totalBytes)} across {cleanupPreview.candidates.length} folder(s) ({cleanupPreview.skippedCount} active or recent items kept safe).
              </p>
              <div className="table-wrap" style={{ marginTop: 10 }}>
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>Select</th>
                      <th>Folder</th>
                      <th>Files</th>
                      <th>Size</th>
                    </tr>
                  </thead>
                  <tbody>
                    {cleanupPreview.candidates.map((c) => (
                      <tr key={c.id}>
                        <td>
                          <input
                            type="checkbox"
                            aria-label={`Include ${c.path}`}
                            checked={selectedCleanIds.includes(c.id)}
                            onChange={(e) => {
                              setSelectedCleanIds((prev) =>
                                e.target.checked ? [...prev, c.id] : prev.filter((x) => x !== c.id),
                              );
                            }}
                          />
                        </td>
                        <td><code>{c.path}</code></td>
                        <td>{c.fileCount}</td>
                        <td>{formatBytes(c.sizeBytes)}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
              <div className="row-actions" style={{ marginTop: 12 }}>
                <button
                  type="button"
                  className="btn btn-danger"
                  disabled={busy || selectedCleanIds.length === 0}
                  onClick={async () => {
                    setBusy(true);
                    setError(null);
                    try {
                      setCleanupOutcome(await executeCleanup(cleanupPreview.previewId, selectedCleanIds));
                      setCleanupPreview(null);
                    } catch (reason) {
                      setError(readableApiError(reason, 'Cleanup execution failed.'));
                    } finally {
                      setBusy(false);
                    }
                  }}
                >
                  Clean selected files
                </button>
              </div>
            </>
          ) : null}

          {cleanupOutcome ? (
            <div className="inline-alert info" style={{ marginTop: 12 }}>
              Removed {cleanupOutcome.deletedFiles} file(s), freed {formatBytes(cleanupOutcome.freedBytes)}.
            </div>
          ) : null}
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
                <code>{storageData.rootPath}</code> · Free: {formatBytes(storageData.freeBytes)} of {formatBytes(storageData.totalBytes)} · {storageData.boundedNote}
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
                        <td><strong>{entry.name}</strong></td>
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
                      <td><strong>{item.name}</strong></td>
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
    </div>
  );
}
