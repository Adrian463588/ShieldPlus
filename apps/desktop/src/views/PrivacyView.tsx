import { useCallback, useEffect, useState } from 'react';
import {
  getPrivacyOverview,
  readableApiError,
  setParentalPolicy,
  type PrivacyOverview,
} from '../api';
import { formatUnixTime } from './format';

export function PrivacyView({
  connected,
  activeTab,
  onTabChange,
}: {
  connected: boolean;
  activeTab?: string;
  onTabChange: (tab: string) => void;
}) {
  const tab = activeTab ?? 'media';
  const [data, setData] = useState<PrivacyOverview | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [customBlocked, setCustomBlocked] = useState('');
  const [exceptionsText, setExceptionsText] = useState('');

  const reload = useCallback(async () => {
    if (!connected) {
      setData(null);
      return;
    }
    setLoading(true);
    setError(null);
    try {
      const ov = await getPrivacyOverview();
      setData(ov);
      setCustomBlocked(ov.parentalPolicy.customBlockedDomains.join(', '));
      setExceptionsText(ov.parentalPolicy.allowedExceptions.join(', '));
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to load privacy audit data.'));
    } finally {
      setLoading(false);
    }
  }, [connected]);

  useEffect(() => {
    if (!connected) return;
    let cancelled = false;
    void getPrivacyOverview()
      .then((ov) => {
        if (!cancelled) {
          setData(ov);
          setCustomBlocked(ov.parentalPolicy.customBlockedDomains.join(', '));
          setExceptionsText(ov.parentalPolicy.allowedExceptions.join(', '));
          setError(null);
        }
      })
      .catch((reason: unknown) => {
        if (!cancelled) setError(readableApiError(reason, 'Unable to load privacy audit data.'));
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
          Start the ShieldPlus service from Dashboard to inspect camera/microphone usage, outdated software risks, and Windows mitigations.
        </p>
      </div>
    );
  }

  return (
    <div>
      <div className="tab-strip" role="tablist" aria-label="Privacy sections">
        {[
          ['media', 'Camera & Mic'],
          ['vulnerabilities', 'Software risks'],
          ['mitigations', 'System protections'],
          ['parental', 'Web filtering'],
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
      {loading && !data ? <p className="muted-note">Auditing system privacy and installed software...</p> : null}

      {data && tab === 'media' ? (
        <section className="surface-panel">
          <div className="panel-header">
            <div>
              <h2 className="panel-title">Camera &amp; microphone access</h2>
              <p className="muted-note">
                {data.mediaAudit.activeCameraCount} active camera · {data.mediaAudit.activeMicrophoneCount} active microphone · {data.mediaAudit.limitations}
              </p>
            </div>
            <button type="button" className="btn btn-compact" onClick={() => void reload()}>
              Refresh
            </button>
          </div>

          {data.mediaAudit.entries.length === 0 ? (
            <p className="muted-note">No application camera or microphone history recorded in Windows settings.</p>
          ) : (
            <div className="table-wrap">
              <table className="data-table">
                <thead>
                  <tr>
                    <th>Application</th>
                    <th>Device</th>
                    <th>Status</th>
                    <th>Last used</th>
                  </tr>
                </thead>
                <tbody>
                  {data.mediaAudit.entries.slice(0, 60).map((entry, idx) => (
                    <tr key={`${entry.deviceKind}-${entry.appId}-${idx}`}>
                      <td>{entry.appName}</td>
                      <td>{entry.deviceKind === 'camera' ? 'Camera' : 'Microphone'}</td>
                      <td>
                        <span className={entry.currentlyInUse ? 'badge badge-warning' : 'badge badge-neutral'}>
                          {entry.currentlyInUse
                            ? 'In use now'
                            : entry.allowed === false
                              ? 'Blocked'
                              : 'Allowed'}
                        </span>
                      </td>
                      <td>{formatUnixTime(entry.lastUsedUnixSeconds)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </section>
      ) : null}

      {data && tab === 'vulnerabilities' ? (
        <section className="surface-panel">
          <div className="panel-header">
            <div>
              <h2 className="panel-title">Installed software &amp; advisory match</h2>
              <p className="muted-note">
                {data.vulnerabilityReport.osVersion} (Build {data.vulnerabilityReport.osBuild}) · {data.vulnerabilityReport.scannedApps} programs checked · {data.vulnerabilityReport.unknownVersionApps} without version metadata.
              </p>
            </div>
            <button type="button" className="btn btn-compact" onClick={() => void reload()}>
              Re-check
            </button>
          </div>
          <p className="muted-note">{data.vulnerabilityReport.limitations}</p>

          {data.vulnerabilityReport.findings.length === 0 ? (
            <p style={{ marginTop: 12 }}>No known vulnerable versions matched against the local advisory feed.</p>
          ) : (
            <div className="table-wrap" style={{ marginTop: 12 }}>
              <table className="data-table">
                <thead>
                  <tr>
                    <th>Program</th>
                    <th>Installed</th>
                    <th>Fixed version</th>
                    <th>Advisory</th>
                    <th>Severity</th>
                  </tr>
                </thead>
                <tbody>
                  {data.vulnerabilityReport.findings.map((f) => (
                    <tr key={f.id}>
                      <td>{f.softwareName}</td>
                      <td>{f.installedVersion}</td>
                      <td>{f.fixedVersion ?? '—'}</td>
                      <td>{f.advisoryId}</td>
                      <td>
                        <span className={f.severity === 'critical' || f.severity === 'high' ? 'badge badge-danger' : 'badge badge-warning'}>
                          {f.severity} ({f.confidence})
                        </span>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </section>
      ) : null}

      {data && tab === 'mitigations' ? (
        <section className="surface-panel">
          <h2 className="panel-title">Windows security &amp; exploit mitigations</h2>
          <p className="muted-note">{data.memoryRootkitGateNote}</p>
          <div className="table-wrap" style={{ marginTop: 12 }}>
            <table className="data-table">
              <thead>
                <tr>
                  <th>Control</th>
                  <th>State</th>
                  <th>Detail</th>
                </tr>
              </thead>
              <tbody>
                {data.mitigations.map((m) => (
                  <tr key={m.name}>
                    <td><strong>{m.name}</strong></td>
                    <td>
                      <span
                        className={
                          m.state === 'enabled'
                            ? 'badge badge-healthy'
                            : m.state === 'disabled'
                              ? 'badge badge-danger'
                              : 'badge badge-warning'
                        }
                      >
                        {m.state}
                      </span>
                    </td>
                    <td>{m.detail}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      ) : null}

      {data && tab === 'parental' ? (
        <section className="surface-panel">
          <h2 className="panel-title">Local parental web filtering</h2>
          <p className="muted-note">{data.parentalPolicy.scopeNote}</p>
          <p className="muted-note">{data.antispamNote}</p>

          <form
            className="form-grid"
            style={{ marginTop: 12 }}
            onSubmit={async (e) => {
              e.preventDefault();
              setError(null);
              try {
                const updated = await setParentalPolicy({
                  ...data.parentalPolicy,
                  customBlockedDomains: customBlocked.split(',').map((s) => s.trim()).filter(Boolean),
                  allowedExceptions: exceptionsText.split(',').map((s) => s.trim()).filter(Boolean),
                });
                setData({ ...data, parentalPolicy: updated });
              } catch (reason) {
                setError(readableApiError(reason, 'Unable to save parental policy.'));
              }
            }}
          >
            <label className="checkbox-row">
              <input
                type="checkbox"
                checked={data.parentalPolicy.enabled}
                onChange={(e) =>
                  setData({
                    ...data,
                    parentalPolicy: { ...data.parentalPolicy, enabled: e.target.checked },
                  })
                }
              />
              <span>Enable local filtering</span>
            </label>
            <div className="field">
              <label htmlFor="par-blocked">Custom blocked domains</label>
              <input
                id="par-blocked"
                className="input"
                value={customBlocked}
                onChange={(e) => setCustomBlocked(e.target.value)}
                placeholder="gambling-filter-test.invalid"
              />
            </div>
            <div className="field">
              <label htmlFor="par-allow">Allowed exceptions</label>
              <input
                id="par-allow"
                className="input"
                value={exceptionsText}
                onChange={(e) => setExceptionsText(e.target.value)}
              />
            </div>
            <button type="submit" className="btn btn-primary">Save filter policy</button>
          </form>
        </section>
      ) : null}
    </div>
  );
}
