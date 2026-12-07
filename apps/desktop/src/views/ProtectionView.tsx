import { useCallback, useEffect, useState } from 'react';
import {
  approveIntegrityBaseline,
  checkIntegrityBaselines,
  configureCanaryDir,
  deleteSchedule,
  dismissBehavioralAlert,
  getAdvancedSecurityOverview,
  getProtectionOverview,
  inspectFileStatic,
  readableApiError,
  remediateBehavioralAlert,
  removeIntegrityBaseline,
  saveSchedule,
  scanRemovableDevice,
  setBehavioralMonitoring,
  setMonitoringEnabled,
  setResourceProfile,
  setUsbPolicy,
  triggerMonitoringReconcile,
  type AdvancedSecurityOverview,
  type ProtectionOverview,
  type ResourceProfile,
  type StaticPeInspection,
  type UsbPolicy,
} from '../api';
import { formatUnixTime } from './format';

export function ProtectionView({
  connected,
  activeTab,
  onTabChange,
  onStatusChanged,
}: {
  connected: boolean;
  activeTab?: string;
  onTabChange: (tab: string) => void;
  onStatusChanged: () => void;
}) {
  const tab = activeTab ?? 'monitoring';
  const [data, setData] = useState<ProtectionOverview | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const [schedName, setSchedName] = useState('');
  const [schedCadence, setSchedCadence] = useState<'daily' | 'weekly' | 'intervalHours'>('daily');
  const [schedHour, setSchedHour] = useState(2);

  const [advData, setAdvData] = useState<AdvancedSecurityOverview | null>(null);
  const [baselinePath, setBaselinePath] = useState('');
  const [canaryDir, setCanaryDir] = useState('');
  const [canaryPending, setCanaryPending] = useState(false);
  const [canaryError, setCanaryError] = useState<string | null>(null);
  const [inspectPath, setInspectPath] = useState('C:\\Windows\\System32\\notepad.exe');
  const [peResult, setPeResult] = useState<StaticPeInspection | null>(null);

  const reload = useCallback(async () => {
    if (!connected) {
      setData(null);
      setAdvData(null);
      return;
    }
    setLoading(true);
    setError(null);
    try {
      const [overview, advanced] = await Promise.all([
        getProtectionOverview(),
        getAdvancedSecurityOverview(),
      ]);
      setData(overview);
      setAdvData(advanced);
      if (advanced.canary.directory && !canaryDir) {
        setCanaryDir(advanced.canary.directory);
      }
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to load protection settings.'));
    } finally {
      setLoading(false);
    }
  }, [connected, canaryDir]);

  useEffect(() => {
    if (!connected) return;
    let cancelled = false;
    void Promise.all([getProtectionOverview(), getAdvancedSecurityOverview()])
      .then(([res, adv]) => {
        if (!cancelled) {
          setData(res);
          setAdvData(adv);
          if (adv.canary.directory) setCanaryDir(adv.canary.directory);
          setError(null);
        }
      })
      .catch((reason: unknown) => {
        if (!cancelled) setError(readableApiError(reason, 'Unable to load protection settings.'));
      });
    return () => {
      cancelled = true;
    };
  }, [connected]);

  if (!connected) {
    return (
      <div className="surface-panel">
        <h2 className="panel-title">Service connection required</h2>
        <p className="muted-note">
          Start the ShieldPlus service from Dashboard to configure background protection, USB scans, and schedules.
        </p>
      </div>
    );
  }

  const toggleMonitoring = async () => {
    if (!data) return;
    setError(null);
    try {
      const next = await setMonitoringEnabled(!data.monitoring.enabled, data.monitoring.policyRevision);
      setData(next);
      onStatusChanged();
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to change monitoring state.'));
    }
  };

  const changeCanary = async (enabled: boolean) => {
    setCanaryError(null);
    setCanaryPending(true);
    try {
      setAdvData(await configureCanaryDir(enabled ? canaryDir.trim() : null, enabled));
    } catch (reason) {
      setCanaryError(readableApiError(reason, 'Could not change the canary marker. Try again.'));
    } finally {
      setCanaryPending(false);
    }
  };

  const canary = advData?.canary;
  const canaryAlerted = canary?.status === 'triggeredAlert' && canary.enabled;
  let canaryLabel = 'Off';
  if (canary?.enabled) {
    if (canaryAlerted) canaryLabel = 'Change detected';
    else if (canary.status === 'blockedOrMissing') canaryLabel = 'Marker unavailable';
    else if (!data?.monitoring.enabled) canaryLabel = 'Waiting for monitoring';
    else if (!data.monitoring.active || data.monitoring.coverageGap) {
      canaryLabel = 'Coverage incomplete';
    } else if (canary.status === 'armedAlertOnly') canaryLabel = 'Armed';
    else canaryLabel = 'Status unknown';
  }

  const handleUsbPolicy = async (policy: UsbPolicy) => {
    setError(null);
    try {
      await setUsbPolicy(policy);
      await reload();
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to update USB policy.'));
    }
  };

  const handleCreateSchedule = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!schedName.trim()) {
      setError('Enter a name for the scheduled scan.');
      return;
    }
    setError(null);
    try {
      await saveSchedule({
        id: '',
        name: schedName.trim(),
        mode: 'quick',
        targets: [],
        cadence: schedCadence,
        hourUtc: Math.max(0, Math.min(23, schedHour)),
        minuteUtc: 0,
        weekday: schedCadence === 'weekly' ? 0 : null,
        intervalHours: schedCadence === 'intervalHours' ? 12 : null,
        timezone: 'UTC',
        missedRunPolicy: 'runOnceOnResume',
        nextRunUnixSeconds: 0,
        lastRunUnixSeconds: null,
        enabled: true,
      });
      setSchedName('');
      await reload();
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to save schedule.'));
    }
  };

  return (
    <div>
      <div className="tab-strip" role="tablist" aria-label="Protection sections">
        {[
          ['monitoring', 'Real-time & Performance'],
          ['usb', 'USB & External Drives'],
          ['behavior', 'Ransomware & Behavior'],
          ['schedules', 'Schedules'],
          ['advanced', 'Integrity & Inspector'],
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
      {notice ? <div className="inline-alert info">{notice}</div> : null}
      {loading && !data ? <p className="muted-note">Loading protection state...</p> : null}

      {data && tab === 'monitoring' ? (
        <>
          <section className="surface-panel">
            <div className="panel-header">
              <div>
                <h2 className="panel-title">User-mode folder monitoring</h2>
                <p className="muted-note">{data.monitoring.enforcementNote}</p>
              </div>
              <div className="row-actions">
                <span className={data.monitoring.active ? 'badge badge-healthy' : 'badge badge-neutral'}>
                  {data.monitoring.active ? 'Active' : 'Off'}
                </span>
                <button type="button" className="btn btn-primary" onClick={() => void toggleMonitoring()}>
                  {data.monitoring.enabled ? 'Turn off' : 'Turn on'}
                </button>
                <button
                  type="button"
                  className="btn"
                  onClick={async () => {
                    await triggerMonitoringReconcile();
                    setNotice('Started background check of monitored folders.');
                  }}
                >
                  Check recent changes
                </button>
              </div>
            </div>
            <div className="kv-list">
              <div className="kv-key">Watched locations</div>
              <div className="kv-val">
                {data.monitoring.watchedPaths.length > 0 ? data.monitoring.watchedPaths.join(', ') : 'None active'}
              </div>
              <div className="kv-key">Processed events</div>
              <div className="kv-val">
                {data.monitoring.processedEvents} processed · {data.monitoring.overflowReconciliations} reconciliations
              </div>
              <div className="kv-key">Kernel on-access blocking</div>
              <div className="kv-val">
                <span className="badge badge-warning">Blocked</span> {data.onAccess.reason}
              </div>
            </div>
          </section>

          <section className="surface-panel">
            <h2 className="panel-title">Power &amp; resource profile</h2>
            <p className="muted-note">
              Adjusts scan pacing on battery or during fullscreen apps.{' '}
              {data.onBattery === true ? 'Battery power detected.' : 'AC power or desktop detected.'}{' '}
              {data.fullscreenDetected ? 'Fullscreen application active.' : ''}
            </p>
            <div className="field" style={{ maxWidth: 280, marginTop: 10 }}>
              <label htmlFor="resource-profile">Resource profile</label>
              <select
                id="resource-profile"
                className="select"
                value={data.resourceProfile}
                onChange={async (e) => {
                  await setResourceProfile(e.target.value as ResourceProfile);
                  await reload();
                  onStatusChanged();
                }}
              >
                <option value="balanced">Balanced (Recommended)</option>
                <option value="performance">Performance</option>
                <option value="battery">Battery saver</option>
                <option value="gaming">Gaming / quiet mode</option>
              </select>
            </div>
          </section>
        </>
      ) : null}

      {data && tab === 'usb' ? (
        <section className="surface-panel">
          <div className="panel-header">
            <div>
              <h2 className="panel-title">USB &amp; removable storage</h2>
              <p className="muted-note">Choose what happens when external drives connect.</p>
            </div>
            <div className="field" style={{ minWidth: 220 }}>
              <label htmlFor="usb-policy">When a drive connects</label>
              <select
                id="usb-policy"
                className="select"
                value={data.usbPolicy}
                onChange={(e) => void handleUsbPolicy(e.target.value as UsbPolicy)}
              >
                <option value="ask">Ask before scanning</option>
                <option value="autoScan">Scan automatically</option>
                <option value="manual">Do not prompt</option>
              </select>
            </div>
          </div>

          {data.devices.length === 0 ? (
            <p className="muted-note">No removable drives are currently connected.</p>
          ) : (
            <div className="table-wrap">
              <table className="data-table">
                <thead>
                  <tr>
                    <th>Drive</th>
                    <th>Label</th>
                    <th>Status</th>
                    <th>Action</th>
                  </tr>
                </thead>
                <tbody>
                  {data.devices.map((dev) => (
                    <tr key={dev.volumeId}>
                      <td><code>{dev.mountPoint}</code></td>
                      <td>{dev.label || 'Removable disk'}</td>
                      <td>{dev.scanStatus}</td>
                      <td>
                        <button
                          type="button"
                          className="btn btn-compact btn-primary"
                          onClick={async () => {
                            await scanRemovableDevice(dev.volumeId);
                            setNotice(`Scanning ${dev.mountPoint}...`);
                          }}
                        >
                          Scan drive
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

      {data && tab === 'behavior' ? (
        <section className="surface-panel">
          <div className="panel-header">
            <div>
              <h2 className="panel-title">Ransomware &amp; suspicious activity heuristics</h2>
              <p className="muted-note">
                Flags rapid file modification bursts detected in monitored user folders for your review.
              </p>
            </div>
            <button
              type="button"
              className="btn btn-primary"
              onClick={async () => {
                await setBehavioralMonitoring(!data.behavioralMonitoringEnabled);
                await reload();
              }}
            >
              {data.behavioralMonitoringEnabled ? 'Turn off detector' : 'Turn on detector'}
            </button>
          </div>

          {data.behavioralAlerts.length === 0 ? (
            <p className="muted-note">No behavioral alerts recorded.</p>
          ) : (
            <div className="table-wrap">
              <table className="data-table">
                <thead>
                  <tr>
                    <th>Detected</th>
                    <th>Evidence</th>
                    <th>Confidence</th>
                    <th>Status</th>
                    <th>Actions</th>
                  </tr>
                </thead>
                <tbody>
                  {data.behavioralAlerts.map((alert) => (
                    <tr key={alert.id}>
                      <td>{formatUnixTime(alert.createdAtUnixSeconds)}</td>
                      <td>
                        <div><strong>{alert.processName}</strong></div>
                        <div className="muted-note">{alert.evidence}</div>
                      </td>
                      <td>{alert.confidencePercent}%</td>
                      <td><span className="badge badge-neutral">{alert.status}</span></td>
                      <td>
                        {alert.status === 'open' ? (
                          <div className="row-actions">
                            <button
                              type="button"
                              className="btn btn-compact btn-primary"
                              onClick={async () => {
                                await remediateBehavioralAlert(alert.id, true);
                                await reload();
                              }}
                            >
                              Quarantine file
                            </button>
                            <button
                              type="button"
                              className="btn btn-compact"
                              onClick={async () => {
                                await dismissBehavioralAlert(alert.id);
                                await reload();
                              }}
                            >
                              Dismiss
                            </button>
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

      {data && tab === 'schedules' ? (
        <>
          <form className="surface-panel form-grid" onSubmit={(e) => void handleCreateSchedule(e)}>
            <div className="field">
              <label htmlFor="sched-name">Schedule name</label>
              <input
                id="sched-name"
                className="input"
                value={schedName}
                onChange={(e) => setSchedName(e.target.value)}
                placeholder="Weekly check"
              />
            </div>
            <div className="field">
              <label htmlFor="sched-cadence">Frequency</label>
              <select
                id="sched-cadence"
                className="select"
                value={schedCadence}
                onChange={(e) => setSchedCadence(e.target.value as 'daily' | 'weekly' | 'intervalHours')}
              >
                <option value="daily">Daily</option>
                <option value="weekly">Weekly</option>
                <option value="intervalHours">Every 12 hours</option>
              </select>
            </div>
            <div className="field">
              <label htmlFor="sched-hour">Hour (UTC)</label>
              <input
                id="sched-hour"
                type="number"
                min={0}
                max={23}
                className="input"
                value={schedHour}
                onChange={(e) => setSchedHour(Number(e.target.value))}
              />
            </div>
            <button type="submit" className="btn btn-primary">Add schedule</button>
          </form>

          <section className="surface-panel">
            <h2 className="panel-title">Configured schedules</h2>
            {data.schedules.length === 0 ? (
              <p className="muted-note">No recurring scans configured yet.</p>
            ) : (
              <div className="table-wrap">
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>Name</th>
                      <th>Frequency</th>
                      <th>Next run</th>
                      <th>Last run</th>
                      <th>Action</th>
                    </tr>
                  </thead>
                  <tbody>
                    {data.schedules.map((s) => (
                      <tr key={s.id}>
                        <td>{s.name}</td>
                        <td>{s.cadence}</td>
                        <td>{formatUnixTime(s.nextRunUnixSeconds)}</td>
                        <td>{formatUnixTime(s.lastRunUnixSeconds)}</td>
                        <td>
                          <button
                            type="button"
                            className="btn btn-compact btn-danger"
                            onClick={async () => {
                              await deleteSchedule(s.id);
                              await reload();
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

      {data && advData && tab === 'advanced' ? (
        <>
          <section className="surface-panel">
            <div className="panel-header">
              <div>
                <h2 className="panel-title">Host Integrity Baselines</h2>
                <p className="muted-note">
                  Record SHA-256 &amp; Authenticode snapshots of critical binaries and detect later modification.
                </p>
              </div>
              <button
                type="button"
                className="btn"
                onClick={async () => {
                  setError(null);
                  try {
                    const updated = await checkIntegrityBaselines();
                    setAdvData((prev) => (prev ? { ...prev, baselines: updated } : prev));
                    setNotice('Integrity baselines verified.');
                  } catch (reason) {
                    setError(readableApiError(reason, 'Baseline check failed.'));
                  }
                }}
              >
                Verify baselines
              </button>
            </div>
            <form
              className="form-grid"
              style={{ marginBottom: 12 }}
              onSubmit={async (e) => {
                e.preventDefault();
                if (!baselinePath.trim()) return;
                setError(null);
                try {
                  const updated = await approveIntegrityBaseline(baselinePath.trim());
                  setAdvData((prev) => (prev ? { ...prev, baselines: updated } : prev));
                  setBaselinePath('');
                } catch (reason) {
                  setError(readableApiError(reason, 'Failed recording baseline.'));
                }
              }}
            >
              <div className="field">
                <label htmlFor="baseline-file-path">Executable or critical file path</label>
                <input
                  id="baseline-file-path"
                  className="input"
                  value={baselinePath}
                  onChange={(e) => setBaselinePath(e.target.value)}
                  placeholder="C:\Windows\System32\notepad.exe"
                />
              </div>
              <button type="submit" className="btn btn-primary" disabled={!baselinePath.trim()}>
                Approve baseline
              </button>
            </form>
            {advData.baselines.length === 0 ? (
              <p className="muted-note">No host integrity baselines approved yet.</p>
            ) : (
              <div className="table-wrap">
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>Path</th>
                      <th>Status</th>
                      <th>Trust</th>
                      <th>SHA-256</th>
                      <th>Action</th>
                    </tr>
                  </thead>
                  <tbody>
                    {advData.baselines.map((b) => (
                      <tr key={b.id}>
                        <td><code>{b.path}</code></td>
                        <td>
                          <span className={`badge ${b.status === 'healthy' ? 'badge-healthy' : 'badge-danger'}`}>
                            {b.status}
                          </span>
                        </td>
                        <td>{b.signatureStatus} {b.publisher ? `(${b.publisher})` : ''}</td>
                        <td><code>{b.sha256.slice(0, 12)}…</code></td>
                        <td>
                          <button
                            type="button"
                            className="btn btn-compact btn-danger"
                            onClick={async () => {
                              const updated = await removeIntegrityBaseline(b.id);
                              setAdvData((prev) => (prev ? { ...prev, baselines: updated } : prev));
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

          <section className="surface-panel" aria-busy={canaryPending}>
            <div className="panel-header">
              <div>
                <h2 className="panel-title">Canary alerts</h2>
                <p className="muted-note">
                  ShieldPlus places a harmless marker in the selected folder and alerts you if Windows reports a change.
                </p>
              </div>
              <span className={`badge ${canaryAlerted ? 'badge-danger' : canaryLabel === 'Coverage incomplete' || canaryLabel === 'Marker unavailable' ? 'badge-warning' : 'badge-neutral'}`} role="status">
                {canaryPending ? 'Saving…' : canaryLabel}
              </span>
            </div>
            <div className="form-grid" style={{ marginBottom: 10 }}>
              <div className="field">
                <label htmlFor="canary-folder">Folder for the marker</label>
                <input
                  id="canary-folder"
                  className="input"
                  value={canaryDir}
                  onChange={(e) => setCanaryDir(e.target.value)}
                  disabled={canaryPending}
                  aria-describedby={canaryError ? 'canary-error' : 'canary-help'}
                  placeholder="C:\Users\…\Documents"
                />
              </div>
              <div className="row-actions" style={{ alignSelf: 'end' }}>
                <button
                  type="button"
                  className="btn btn-primary"
                  disabled={!canaryDir.trim() || canaryPending}
                  onClick={() => void changeCanary(true)}
                >
                  {advData.canary.enabled ? 'Replace marker' : 'Arm marker'}
                </button>
                {advData.canary.enabled ? (
                  <button
                    type="button"
                    className="btn"
                    disabled={canaryPending}
                    onClick={() => void changeCanary(false)}
                  >
                    Disarm marker
                  </button>
                ) : null}
              </div>
            </div>
            <p className="muted-note" id="canary-help">
              Folder monitoring must be on to receive alerts. Disarming leaves the marker in the folder.
            </p>
            {canaryError ? <p className="inline-alert error" id="canary-error" role="alert">{canaryError}</p> : null}
            {advData.canary.lastEventDetail ? (
              <p className="inline-alert info">Last alert · {advData.canary.lastEventDetail}</p>
            ) : null}
          </section>

          <section className="surface-panel">
            <h2 className="panel-title">Static PE Header &amp; Authenticode Inspector</h2>
            <p className="muted-note">
              Inspects PE architecture, sections, and Windows Authenticode/Catalog signature trust read-only without executing the file.
            </p>
            <form
              className="form-grid"
              style={{ marginTop: 10, marginBottom: 12 }}
              onSubmit={async (e) => {
                e.preventDefault();
                if (!inspectPath.trim()) return;
                setError(null);
                try {
                  setPeResult(await inspectFileStatic(inspectPath.trim()));
                } catch (reason) {
                  setError(readableApiError(reason, 'Static inspection failed.'));
                }
              }}
            >
              <div className="field">
                <label htmlFor="pe-inspect-path">Target binary path</label>
                <input
                  id="pe-inspect-path"
                  className="input"
                  value={inspectPath}
                  onChange={(e) => setInspectPath(e.target.value)}
                />
              </div>
              <button type="submit" className="btn btn-primary" disabled={!inspectPath.trim()}>
                Inspect file
              </button>
            </form>
            {peResult ? (
              <div className="kv-list">
                <div className="kv-key">PE Format</div>
                <div className="kv-val">
                  {peResult.isPe ? `${peResult.machine ?? 'PE'} · ${peResult.is64Bit ? '64-bit' : '32-bit'} · ${peResult.subsystem ?? 'Unknown subsystem'}` : 'Non-PE file'}
                </div>
                <div className="kv-key">Signature &amp; Publisher</div>
                <div className="kv-val">
                  <span className={`badge ${peResult.signatureStatus === 'verified' ? 'badge-healthy' : 'badge-warning'}`}>
                    {peResult.signatureStatus}
                  </span>{' '}
                  {peResult.publisher ?? 'No publisher certificate'}
                </div>
                <div className="kv-key">Sections ({peResult.sectionCount})</div>
                <div className="kv-val"><code>{peResult.sectionNames.join(', ') || 'None'}</code></div>
                <div className="kv-key">SHA-256</div>
                <div className="kv-val"><code>{peResult.sha256}</code></div>
              </div>
            ) : null}
          </section>

          <section className="surface-panel">
            <h2 className="panel-title">Correlated Detections &amp; Deferred Boundaries</h2>
            {advData.correlatedThreats.length === 0 ? (
              <p className="muted-note">No correlated multi-engine threat events recorded yet.</p>
            ) : (
              <div className="table-wrap" style={{ marginBottom: 12 }}>
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>Subject</th>
                      <th>Engines</th>
                      <th>Hits</th>
                      <th>Summary</th>
                    </tr>
                  </thead>
                  <tbody>
                    {advData.correlatedThreats.map((c) => (
                      <tr key={c.id}>
                        <td><code>{c.subjectPath}</code></td>
                        <td>{c.engines.join(', ')}</td>
                        <td>{c.hitCount}</td>
                        <td>{c.summary}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
            <details style={{ marginTop: 10 }}>
              <summary style={{ cursor: 'pointer', fontWeight: 600 }}>
                Reference repository audit ledger ({advData.repoAudits.length} audited) &amp; deferred capabilities
              </summary>
              <div className="table-wrap" style={{ marginTop: 10 }}>
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>Repository</th>
                      <th>License</th>
                      <th>Decision</th>
                      <th>Features</th>
                    </tr>
                  </thead>
                  <tbody>
                    {advData.repoAudits.map((r) => (
                      <tr key={r.repo}>
                        <td><code>{r.repo}</code></td>
                        <td>{r.licenseSpdx}</td>
                        <td>{r.decision}</td>
                        <td>{r.featureIds}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </details>
          </section>
        </>
      ) : null}
    </div>
  );
}
