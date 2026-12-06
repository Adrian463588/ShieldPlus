import { useEffect, useState } from 'react';
import {
  exportActivityEvents,
  exportScanReport,
  getScanHistory,
  getScanReport,
  listActivityEvents,
  listNotifications,
  markNotificationRead,
  readableApiError,
  type ActivityEvent,
  type NotificationItem,
  type ScanHistoryEntry,
  type ScanReport,
} from '../api';
import { ScanReportView, scanStatusLabel } from '../ScanReportView';
import type { NavId } from '../screens';
import { formatUnixTime, triggerTextDownload } from './format';

export function ActivityView({
  connected,
  activeTab,
  onTabChange,
  onNavigate,
  onRefreshNotifications,
}: {
  connected: boolean;
  activeTab?: string;
  onTabChange: (tab: string) => void;
  onNavigate: (nav: NavId, tab?: string) => void;
  onRefreshNotifications: () => void;
}) {
  const tab = activeTab ?? 'events';
  const [category, setCategory] = useState<string>('all');
  const [events, setEvents] = useState<ActivityEvent[]>([]);
  const [eventPage, setEventPage] = useState(0);
  const [eventsHasMore, setEventsHasMore] = useState(false);

  const [history, setHistory] = useState<ScanHistoryEntry[]>([]);
  const [historyPage, setHistoryPage] = useState(0);
  const [historyHasMore, setHistoryHasMore] = useState(false);
  const [selectedReport, setSelectedReport] = useState<ScanReport | null>(null);

  const [notifications, setNotifications] = useState<NotificationItem[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!connected) return;
    let cancelled = false;
    if (tab === 'events') {
      void listActivityEvents(category === 'all' ? null : category, eventPage)
        .then((page) => {
          if (!cancelled) {
            setEvents(page.entries);
            setEventsHasMore(page.hasMore);
            setError(null);
          }
        })
        .catch((r: unknown) => {
          if (!cancelled) setError(readableApiError(r, 'Unable to load activity log.'));
        });
    } else if (tab === 'history') {
      void getScanHistory(historyPage)
        .then((page) => {
          if (!cancelled) {
            setHistory(page.entries);
            setHistoryHasMore(page.hasMore);
            setError(null);
          }
        })
        .catch((r: unknown) => {
          if (!cancelled) setError(readableApiError(r, 'Unable to load scan history.'));
        });
    } else if (tab === 'notifications') {
      void listNotifications()
        .then((res) => {
          if (!cancelled) {
            setNotifications(res);
            setError(null);
          }
        })
        .catch((r: unknown) => {
          if (!cancelled) setError(readableApiError(r, 'Unable to load notifications.'));
        });
    }
    return () => {
      cancelled = true;
    };
  }, [connected, tab, category, eventPage, historyPage]);

  if (!connected) {
    return (
      <div className="surface-panel">
        <h2 className="panel-title">Service connection required</h2>
        <p className="muted-note">
          Start the ShieldPlus service from Dashboard to browse saved scan reports, security activity events, and notifications.
        </p>
      </div>
    );
  }

  return (
    <div>
      {selectedReport ? (
        <div>
          <nav className="breadcrumb" aria-label="Breadcrumb">
            <button type="button" className="link-btn" onClick={() => setSelectedReport(null)}>
              Activity
            </button>
            <span>/</span>
            <span>Scan report</span>
          </nav>
          <ScanReportView
            report={selectedReport}
            heading={`Scan report (${selectedReport.jobId})`}
            onExport={async (id) => {
              const json = await exportScanReport(id, true);
              triggerTextDownload(`shieldplus-scan-${id}.json`, json);
            }}
          />
        </div>
      ) : (
        <>
          <div className="tab-strip" role="tablist" aria-label="Activity sections">
            {[
              ['events', 'Security log'],
              ['history', 'Scan history'],
              ['notifications', 'Notifications'],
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

          {tab === 'events' ? (
            <section className="surface-panel">
              <div className="panel-header">
                <div className="field" style={{ minWidth: 180 }}>
                  <label htmlFor="evt-cat">Filter category</label>
                  <select
                    id="evt-cat"
                    className="select"
                    value={category}
                    onChange={(e) => {
                      setEventPage(0);
                      setCategory(e.target.value);
                    }}
                  >
                    <option value="all">All categories</option>
                    <option value="scan">Scan</option>
                    <option value="quarantine">Quarantine</option>
                    <option value="monitoring">Monitoring</option>
                    <option value="canary">Canary</option>
                    <option value="integrity">Integrity</option>
                    <option value="behavioral">Behavior</option>
                    <option value="firewall">Firewall</option>
                    <option value="dns">DNS &amp; Web</option>
                    <option value="utilities">Utilities</option>
                    <option value="update">Updates</option>
                  </select>
                </div>
                <button
                  type="button"
                  className="btn"
                  onClick={async () => {
                    const out = await exportActivityEvents(true);
                    triggerTextDownload('shieldplus-activity-redacted.json', out);
                  }}
                >
                  Export log (redacted)
                </button>
              </div>

              {events.length === 0 ? (
                <p className="muted-note">No security events recorded for this filter yet.</p>
              ) : (
                <div className="table-wrap">
                  <table className="data-table">
                    <thead>
                      <tr>
                        <th>Time</th>
                        <th>Category</th>
                        <th>Event</th>
                        <th>Summary</th>
                      </tr>
                    </thead>
                    <tbody>
                      {events.map((ev) => (
                        <tr key={ev.id}>
                          <td>{formatUnixTime(ev.timestampUnixSeconds)}</td>
                          <td><span className="badge badge-neutral">{ev.category}</span></td>
                          <td><strong>{ev.title}</strong></td>
                          <td>{ev.summary}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}

              <div className="row-actions" style={{ marginTop: 12 }}>
                <button
                  type="button"
                  className="btn btn-compact"
                  disabled={eventPage === 0}
                  onClick={() => setEventPage((p) => Math.max(0, p - 1))}
                >
                  Previous
                </button>
                <button
                  type="button"
                  className="btn btn-compact"
                  disabled={!eventsHasMore}
                  onClick={() => setEventPage((p) => p + 1)}
                >
                  Next
                </button>
              </div>
            </section>
          ) : null}

          {tab === 'history' ? (
            <section className="surface-panel">
              <h2 className="panel-title">Saved scan runs</h2>
              {history.length === 0 ? (
                <p className="muted-note">No completed or partial scans saved yet.</p>
              ) : (
                <div className="table-wrap">
                  <table className="data-table">
                    <thead>
                      <tr>
                        <th>Finished</th>
                        <th>Mode</th>
                        <th>Status</th>
                        <th>Checked</th>
                        <th>Detected</th>
                        <th>Report</th>
                      </tr>
                    </thead>
                    <tbody>
                      {history.map((item) => (
                        <tr key={item.jobId}>
                          <td>{formatUnixTime(item.endedAtUnixSeconds)}</td>
                          <td>{item.mode}</td>
                          <td>{scanStatusLabel(item.status)}</td>
                          <td>{item.scannedFiles}</td>
                          <td>{item.detectedFiles}</td>
                          <td>
                            <button
                              type="button"
                              className="btn btn-compact"
                              onClick={async () => {
                                const report = await getScanReport(item.jobId);
                                if (report) setSelectedReport(report);
                              }}
                            >
                              Open
                            </button>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
              <div className="row-actions" style={{ marginTop: 12 }}>
                <button
                  type="button"
                  className="btn btn-compact"
                  disabled={historyPage === 0}
                  onClick={() => setHistoryPage((p) => Math.max(0, p - 1))}
                >
                  Previous
                </button>
                <button
                  type="button"
                  className="btn btn-compact"
                  disabled={!historyHasMore}
                  onClick={() => setHistoryPage((p) => p + 1)}
                >
                  Next
                </button>
              </div>
            </section>
          ) : null}

          {tab === 'notifications' ? (
            <section className="surface-panel">
              <h2 className="panel-title">Notifications</h2>
              {notifications.length === 0 ? (
                <p className="muted-note">No alerts or notifications.</p>
              ) : (
                <div className="table-wrap">
                  <table className="data-table">
                    <thead>
                      <tr>
                        <th>Time</th>
                        <th>Title</th>
                        <th>Message</th>
                        <th>Actions</th>
                      </tr>
                    </thead>
                    <tbody>
                      {notifications.map((n) => (
                        <tr key={n.id}>
                          <td>{formatUnixTime(n.timestampUnixSeconds)}</td>
                          <td>
                            <strong>{n.title}</strong>{' '}
                            {!n.read ? <span className="badge badge-warning">New</span> : null}
                          </td>
                          <td>{n.body}</td>
                          <td className="row-actions">
                            <button
                              type="button"
                              className="btn btn-compact"
                              onClick={() => {
                                const route = n.actionRoute.replace(/^\/?/, '');
                                if (route === 'protection') onNavigate('protection');
                                else if (route === 'scan') onNavigate('scan');
                                else onNavigate('dashboard');
                              }}
                            >
                              Open
                            </button>
                            {!n.read ? (
                              <button
                                type="button"
                                className="btn btn-compact"
                                onClick={async () => {
                                  setNotifications(await markNotificationRead(n.id));
                                  onRefreshNotifications();
                                }}
                              >
                                Mark read
                              </button>
                            ) : null}
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}
            </section>
          ) : null}
        </>
      )}
    </div>
  );
}
