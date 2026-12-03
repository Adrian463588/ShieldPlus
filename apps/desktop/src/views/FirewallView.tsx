import { useCallback, useEffect, useState } from 'react';
import {
  addDnsRule,
  applyFirewallRule,
  deleteFirewallRule,
  enableFirewallProfile,
  getNetworkOverview,
  pickScanTargets,
  readableApiError,
  removeDnsRule,
  rollbackFirewallRules,
  setDnsProtection,
  type FirewallAction,
  type FirewallDirection,
  type FirewallProfile,
  type FirewallRuleEntry,
  type NetworkOverview,
} from '../api';

export function FirewallView({
  connected,
  activeTab,
  onTabChange,
}: {
  connected: boolean;
  activeTab?: string;
  onTabChange: (tab: string) => void;
}) {
  const tab = activeTab ?? 'rules';
  const [data, setData] = useState<NetworkOverview | null>(null);
  const [loading, setLoading] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const [ruleName, setRuleName] = useState('');
  const [appPath, setAppPath] = useState('*');
  const [direction, setDirection] = useState<FirewallDirection>('outbound');
  const [action, setAction] = useState<FirewallAction>('block');
  const [profile, setProfile] = useState<FirewallProfile>('all');
  const [protocol, setProtocol] = useState<'ANY' | 'TCP' | 'UDP'>('ANY');
  const [port, setPort] = useState('');
  const [dnsDomain, setDnsDomain] = useState('');
  const [dnsAction, setDnsAction] = useState<'block' | 'allow'>('block');

  const reload = useCallback(async () => {
    if (!connected) {
      setData(null);
      return;
    }
    setLoading(true);
    setError(null);
    try {
      setData(await getNetworkOverview());
    } catch (reason) {
      setError(readableApiError(reason, 'Unable to read firewall and network status.'));
    } finally {
      setLoading(false);
    }
  }, [connected]);

  useEffect(() => {
    if (!connected) return;
    let cancelled = false;
    void getNetworkOverview()
      .then((res) => {
        if (!cancelled) {
          setData(res);
          setError(null);
        }
      })
      .catch((reason: unknown) => {
        if (!cancelled) setError(readableApiError(reason, 'Unable to read firewall and network status.'));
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
          Start the ShieldPlus service from Dashboard to inspect Windows Firewall profiles, active connections, and DNS protection.
        </p>
      </div>
    );
  }

  return (
    <div>
      <div className="tab-strip" role="tablist" aria-label="Firewall and network sections">
        {[
          ['rules', 'Application rules'],
          ['connections', 'Active connections'],
          ['web', 'DNS & Web protection'],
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
      {loading && !data ? <p className="muted-note">Loading network telemetry...</p> : null}

      {data && tab === 'rules' ? (
        <>
          <div className="profile-strip">
            {data.profiles.map((p) => (
              <div key={p.profile} className="profile-chip">
                <span><strong>{p.profile.toUpperCase()}</strong></span>
                <span className={p.enabled === true ? 'badge badge-healthy' : p.enabled === false ? 'badge badge-danger' : 'badge badge-neutral'}>
                  {p.enabled === true ? 'On' : p.enabled === false ? 'Off' : 'Unknown'}
                </span>
                {p.enabled === false ? (
                  <button
                    type="button"
                    className="btn btn-compact"
                    disabled={busy}
                    onClick={async () => {
                      setError(null);
                      setNotice(null);
                      setBusy(true);
                      try {
                        const updated = await enableFirewallProfile(p.profile);
                        setData(updated);
                        setNotice(`Enabled Windows Firewall ${p.profile.toUpperCase()} profile.`);
                      } catch (reason) {
                        setError(readableApiError(reason, `Unable to enable Windows Firewall ${p.profile} profile.`));
                      } finally {
                        setBusy(false);
                      }
                    }}
                  >
                    Turn on
                  </button>
                ) : null}
              </div>
            ))}
          </div>

          <form
            className="surface-panel form-grid"
            onSubmit={async (e) => {
              e.preventDefault();
              setError(null);
              setNotice(null);
              if (!ruleName.trim()) {
                setError('Enter a rule name first.');
                return;
              }
              setBusy(true);
              try {
                await applyFirewallRule({
                  id: null,
                  name: ruleName.trim(),
                  applicationPath: appPath.trim() || '*',
                  direction,
                  action,
                  profile,
                  protocol,
                  port: protocol === 'ANY' ? null : (port.trim() || null),
                  enabled: true,
                  expectedRevision: null,
                });
                setRuleName('');
                setPort('');
                setNotice('Applied Windows Firewall rule under ShieldPlus namespace.');
                await reload();
              } catch (reason) {
                setError(readableApiError(reason, 'Failed applying firewall rule.'));
              } finally {
                setBusy(false);
              }
            }}
          >
            <div className="field">
              <label htmlFor="fw-name">Rule name</label>
              <input
                id="fw-name"
                className="input"
                value={ruleName}
                onChange={(e) => setRuleName(e.target.value)}
                placeholder="Block telemetry sample"
              />
            </div>
            <div className="field">
              <label htmlFor="fw-app">Program path or *</label>
              <div className="row-actions" style={{ gap: 6 }}>
                <input
                  id="fw-app"
                  className="input"
                  value={appPath}
                  onChange={(e) => setAppPath(e.target.value)}
                  placeholder="* or C:\Path\To\app.exe"
                />
                <button
                  type="button"
                  className="btn btn-compact"
                  disabled={busy}
                  onClick={async () => {
                    try {
                      const picked = await pickScanTargets('files');
                      if (picked.length > 0) setAppPath(picked[0]);
                    } catch {
                      /* user cancelled dialog */
                    }
                  }}
                >
                  Browse
                </button>
              </div>
            </div>
            <div className="field">
              <label htmlFor="fw-dir">Direction</label>
              <select id="fw-dir" className="select" value={direction} onChange={(e) => setDirection(e.target.value as FirewallDirection)}>
                <option value="outbound">Outbound</option>
                <option value="inbound">Inbound</option>
              </select>
            </div>
            <div className="field">
              <label htmlFor="fw-act">Action</label>
              <select id="fw-act" className="select" value={action} onChange={(e) => setAction(e.target.value as FirewallAction)}>
                <option value="block">Block</option>
                <option value="allow">Allow</option>
              </select>
            </div>
            <div className="field">
              <label htmlFor="fw-prof">Profile</label>
              <select id="fw-prof" className="select" value={profile} onChange={(e) => setProfile(e.target.value as FirewallProfile)}>
                <option value="all">All profiles</option>
                <option value="domain">Domain</option>
                <option value="private">Private</option>
                <option value="public">Public</option>
              </select>
            </div>
            <div className="field">
              <label htmlFor="fw-proto">Protocol</label>
              <select
                id="fw-proto"
                className="select"
                value={protocol}
                onChange={(e) => {
                  const next = e.target.value as 'ANY' | 'TCP' | 'UDP';
                  setProtocol(next);
                  if (next === 'ANY') setPort('');
                }}
              >
                <option value="ANY">Any protocol</option>
                <option value="TCP">TCP</option>
                <option value="UDP">UDP</option>
              </select>
            </div>
            <div className="field">
              <label htmlFor="fw-port">{direction === 'outbound' ? 'Remote port (optional)' : 'Local port (optional)'}</label>
              <input
                id="fw-port"
                className="input"
                value={port}
                disabled={protocol === 'ANY'}
                onChange={(e) => setPort(e.target.value)}
                placeholder={protocol === 'ANY' ? 'Select TCP or UDP' : '443 or 80,443'}
              />
            </div>
            <button type="submit" className="btn btn-primary" disabled={busy}>
              {busy ? 'Applying...' : 'Apply rule'}
            </button>
          </form>

          <section className="surface-panel">
            <div className="panel-header">
              <div>
                <h2 className="panel-title">ShieldPlus-owned Windows Firewall rules</h2>
                <p className="muted-note">
                  Built-in Windows Firewall policies remain untouched. Rules apply directly in elevated Administrator sessions, or request Windows UAC when running in standard user mode.
                </p>
              </div>
              {data.rules.length > 0 ? (
                <button
                  type="button"
                  className="btn btn-compact btn-danger"
                  disabled={busy}
                  onClick={async () => {
                    setError(null);
                    setNotice(null);
                    setBusy(true);
                    try {
                      await rollbackFirewallRules();
                      setNotice('Removed all ShieldPlus-created firewall rules.');
                      await reload();
                    } catch (reason) {
                      setError(readableApiError(reason, 'Unable to roll back firewall rules.'));
                    } finally {
                      setBusy(false);
                    }
                  }}
                >
                  Reset ShieldPlus rules
                </button>
              ) : null}
            </div>
            {data.rules.length === 0 ? (
              <p className="muted-note">No ShieldPlus application rules are configured.</p>
            ) : (
              <div className="table-wrap">
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>Rule</th>
                      <th>Program</th>
                      <th>Direction / Protocol</th>
                      <th>Action</th>
                      <th>State</th>
                      <th>Controls</th>
                    </tr>
                  </thead>
                  <tbody>
                    {data.rules.map((r: FirewallRuleEntry) => (
                      <tr key={r.id}>
                        <td>{r.name}</td>
                        <td><code>{r.applicationPath || '*'}</code></td>
                        <td>
                          {r.direction} · {r.protocol}
                          {r.port ? `:${r.port}` : ''}
                        </td>
                        <td>{r.action}</td>
                        <td>
                          <span className={`badge ${r.enabled && r.appliedInWindows ? 'badge-healthy' : 'badge-neutral'}`}>
                            {!r.appliedInWindows ? 'Pending' : r.enabled ? 'Enabled' : 'Disabled'}
                          </span>
                        </td>
                        <td>
                          <div className="row-actions">
                            <button
                              type="button"
                              className="btn btn-compact"
                              disabled={busy}
                              onClick={async () => {
                                setError(null);
                                setNotice(null);
                                setBusy(true);
                                try {
                                  await applyFirewallRule({
                                    id: r.id,
                                    name: r.name,
                                    applicationPath: r.applicationPath || '*',
                                    direction: r.direction,
                                    action: r.action,
                                    profile: r.profile,
                                    protocol: r.protocol,
                                    port: r.port,
                                    enabled: !r.enabled,
                                    expectedRevision: r.revision,
                                  });
                                  setNotice(`${r.enabled ? 'Disabled' : 'Enabled'} firewall rule "${r.name}".`);
                                  await reload();
                                } catch (reason) {
                                  setError(readableApiError(reason, 'Unable to toggle rule.'));
                                } finally {
                                  setBusy(false);
                                }
                              }}
                            >
                              {r.enabled ? 'Disable' : 'Enable'}
                            </button>
                            <button
                              type="button"
                              className="btn btn-compact btn-danger"
                              disabled={busy}
                              onClick={async () => {
                                setError(null);
                                setNotice(null);
                                setBusy(true);
                                try {
                                  await deleteFirewallRule(r.id, r.revision);
                                  setNotice(`Removed firewall rule "${r.name}".`);
                                  await reload();
                                } catch (reason) {
                                  setError(readableApiError(reason, 'Unable to remove rule.'));
                                } finally {
                                  setBusy(false);
                                }
                              }}
                            >
                              Delete
                            </button>
                          </div>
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

      {data && tab === 'connections' ? (
        <section className="surface-panel">
          <div className="panel-header">
            <div>
              <h2 className="panel-title">Active TCP &amp; UDP endpoints</h2>
              <p className="muted-note">Live socket table reported directly by Windows IP Helper APIs.</p>
            </div>
            <button type="button" className="btn btn-compact" onClick={() => void reload()}>
              Refresh
            </button>
          </div>
          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th>Application</th>
                  <th>Protocol</th>
                  <th>Local address</th>
                  <th>Remote address</th>
                  <th>State</th>
                  <th>Action</th>
                </tr>
              </thead>
              <tbody>
                {data.connections.map((c, idx) => (
                  <tr key={`${c.protocol}-${c.localAddr}-${c.localPort}-${c.pid}-${idx}`}>
                    <td>
                      <strong>{c.processName}</strong> (PID {c.pid})
                    </td>
                    <td>{c.protocol}</td>
                    <td><code>{c.localAddr}:{c.localPort}</code></td>
                    <td>{c.remoteAddr ? <code>{c.remoteAddr}:{c.remotePort ?? 0}</code> : '—'}</td>
                    <td>{c.state}</td>
                    <td>
                      {c.processPath ? (
                        <button
                          type="button"
                          className="btn btn-compact"
                          onClick={() => {
                            setRuleName(`Block ${c.processName}`);
                            setAppPath(c.processPath ?? '*');
                            setDirection('outbound');
                            setAction('block');
                            setProtocol('ANY');
                            setPort('');
                            setNotice(`Prepared outbound block rule for ${c.processName}. Review and click Apply rule.`);
                            onTabChange('rules');
                          }}
                        >
                          Block app
                        </button>
                      ) : (
                        <span className="muted-note">—</span>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>
      ) : null}

      {data && tab === 'web' ? (
        <>
          <section className="surface-panel">
            <div className="panel-header">
              <div>
                <h2 className="panel-title">Malicious domain &amp; tracker filtering</h2>
                <p className="muted-note">
                  {data.dns.resolverStatus} · {data.dns.blockedDomainsCount} active blocked domain rules.
                </p>
              </div>
              <div className="row-actions">
                <button
                  type="button"
                  className="btn btn-primary"
                  onClick={async () => {
                    setError(null);
                    try {
                      await setDnsProtection(!data.dns.enabled, false);
                      await reload();
                    } catch (reason) {
                      setError(readableApiError(reason, 'Unable to toggle DNS protection.'));
                    }
                  }}
                >
                  {data.dns.enabled ? 'Turn off policy' : 'Turn on policy'}
                </button>
                <button
                  type="button"
                  className="btn"
                  onClick={async () => {
                    setError(null);
                    try {
                      await setDnsProtection(true, true);
                      setNotice('Applied system hosts sinkhole entries.');
                      await reload();
                    } catch (reason) {
                      setError(readableApiError(reason, 'Hosts sinkhole requires Administrator elevation.'));
                    }
                  }}
                >
                  Sync system hosts file
                </button>
              </div>
            </div>
            <p className="muted-note">{data.dns.dohLimitationNote}</p>
          </section>

          <form
            className="surface-panel form-grid"
            onSubmit={async (e) => {
              e.preventDefault();
              setError(null);
              try {
                await addDnsRule(dnsDomain, dnsAction, 'custom');
                setDnsDomain('');
                await reload();
              } catch (reason) {
                setError(readableApiError(reason, 'Unable to add domain rule.'));
              }
            }}
          >
            <div className="field">
              <label htmlFor="dns-domain">Domain</label>
              <input
                id="dns-domain"
                className="input"
                value={dnsDomain}
                onChange={(e) => setDnsDomain(e.target.value)}
                placeholder="tracker-telemetry.invalid"
              />
            </div>
            <div className="field">
              <label htmlFor="dns-action">Action</label>
              <select
                id="dns-action"
                className="select"
                value={dnsAction}
                onChange={(e) => setDnsAction(e.target.value as 'block' | 'allow')}
              >
                <option value="block">Block</option>
                <option value="allow">Allow exception</option>
              </select>
            </div>
            <button type="submit" className="btn btn-primary">Save domain rule</button>
          </form>

          {data.dns.customRules.length > 0 ? (
            <section className="surface-panel">
              <h2 className="panel-title">Custom domain rules</h2>
              <div className="table-wrap">
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>Domain</th>
                      <th>Action</th>
                      <th>Category</th>
                      <th>Remove</th>
                    </tr>
                  </thead>
                  <tbody>
                    {data.dns.customRules.map((rule) => (
                      <tr key={rule.id}>
                        <td><code>{rule.domain}</code></td>
                        <td>{rule.action}</td>
                        <td>{rule.category}</td>
                        <td>
                          <button
                            type="button"
                            className="btn btn-compact btn-danger"
                            onClick={async () => {
                              await removeDnsRule(rule.id);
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
            </section>
          ) : null}

          <section className="surface-panel">
            <h2 className="panel-title">Browser Web Guard extension</h2>
            <p className="muted-note">{data.browserExtension.limitationNote}</p>
            <div className="kv-list" style={{ marginTop: 10 }}>
              <div className="kv-key">Extension status</div>
              <div className="kv-val">{data.browserExtension.statusLabel}</div>
              <div className="kv-key">Detected browsers</div>
              <div className="kv-val">
                {data.browserExtension.connectedBrowsers.length > 0
                  ? data.browserExtension.connectedBrowsers.join(', ')
                  : 'None detected'}
              </div>
              <div className="kv-key">Unpacked extension path</div>
              <div className="kv-val">
                <code>{data.browserExtension.bundlePath ?? 'Unavailable'}</code>
              </div>
            </div>
          </section>
        </>
      ) : null}
    </div>
  );
}
