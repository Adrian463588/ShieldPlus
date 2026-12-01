import { useCallback, useEffect, useState } from 'react';
import {
  deleteSchedule,
  dismissBehavioralAlert,
  getProtectionOverview,
  readableApiError,
  remediateBehavioralAlert,
  saveSchedule,
  scanRemovableDevice,
  setBehavioralMonitoring,
  setMonitoringEnabled,
  setResourceProfile,
  setUsbPolicy,
  triggerMonitoringReconcile,
  type ProtectionOverview,
  type ResourceProfile,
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

  const reload = useCallback(async () => {
    if (!connected) {
      setData(null);
      return;
    }
    setLoading(true);
    setError(null);
    try {
      setData(await getProtectionOverview());
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to load protection settings.'));
    } finally {
      setLoading(false);
    }
  }, [connected]);

  useEffect(() => {
    if (!connected) return;
    let cancelled = false;
    void getProtectionOverview()
      .then((res) => {
        if (!cancelled) {
          setData(res);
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
    </div>
  );
}
