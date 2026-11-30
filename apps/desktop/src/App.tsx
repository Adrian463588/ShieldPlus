import { useCallback, useEffect, useMemo, useState } from 'react';
import { isTauri } from '@tauri-apps/api/core';
import { cancelScan, getLastScan, getRuntimeStatus, readableApiError, startQuickScan, type RuntimeStatus, type ScanProgress, type ScanReport } from './api';
import { routeFromHash, screenById, screens, type ScreenId } from './screens';

type ThemeChoice = 'system' | 'light' | 'dark';

const themeKey = 'shieldplus-theme';

function readTheme(): ThemeChoice {
  try {
    const saved = localStorage.getItem(themeKey);
    return saved === 'light' || saved === 'dark' ? saved : 'system';
  } catch {
    return 'system';
  }
}

function resolvedTheme(choice: ThemeChoice): 'light' | 'dark' {
  return choice === 'system'
    ? (window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light')
    : choice;
}

export function App() {
  const [active, setActive] = useState<ScreenId>(() => routeFromHash(window.location.hash));
  const [theme, setTheme] = useState<ThemeChoice>(readTheme);
  const [nativeStatus, setNativeStatus] = useState<RuntimeStatus | null>(null);
  const [lastScan, setLastScan] = useState<ScanReport | null>(null);
  const [scanProgress, setScanProgress] = useState<ScanProgress | null>(null);
  const [scanReport, setScanReport] = useState<ScanReport | null>(null);
  const [scanPending, setScanPending] = useState(false);
  const [cancelPending, setCancelPending] = useState(false);
  const [scanError, setScanError] = useState<string | null>(null);
  const [bridgeState, setBridgeState] = useState<'checking' | 'connected' | 'browser' | 'disconnected'>(() => isTauri() ? 'checking' : 'browser');
  const activeScreen = screenById.get(active) ?? screenById.get('dashboard')!;
  const groups = useMemo(() => [...new Set(screens.map(({ group }) => group))], []);

  useEffect(() => {
    const syncRoute = () => setActive(routeFromHash(window.location.hash));
    if (!window.location.hash) window.location.hash = '/dashboard';
    window.addEventListener('hashchange', syncRoute);
    syncRoute();
    return () => window.removeEventListener('hashchange', syncRoute);
  }, []);

  useEffect(() => {
    document.documentElement.dataset.theme = resolvedTheme(theme);
    try {
      localStorage.setItem(themeKey, theme);
    } catch {
      // Theme still applies for this session when browser storage is unavailable.
    }
  }, [theme]);

  useEffect(() => {
    if (!isTauri()) return;
    let active = true;
    Promise.all([getRuntimeStatus(), getLastScan()])
      .then(([status, report]) => {
        if (!active) return;
        setNativeStatus(status);
        setLastScan(report);
        setBridgeState('connected');
      })
      .catch(() => { if (active) setBridgeState('disconnected'); });
    return () => { active = false; };
  }, []);

  const runQuickScan = useCallback(async () => {
    setScanPending(true);
    setScanError(null);
    setScanReport(null);
    setScanProgress(null);
    try {
      const report = await startQuickScan(setScanProgress);
      setScanReport(report);
      setLastScan(report);
      setScanProgress({
        jobId: report.jobId,
        status: report.status,
        currentPath: null,
        scannedFiles: report.scannedFiles,
        skippedFiles: report.skippedFiles,
        detectedFiles: report.detectedFiles,
        errorFiles: report.errorFiles,
      });
    } catch (error) {
      setScanProgress(null);
      setScanError(readableApiError(error, 'The scan could not start. Check the engine status, then try again.'));
    } finally {
      setScanPending(false);
      setCancelPending(false);
    }
  }, []);

  const stopQuickScan = useCallback(async () => {
    if (!scanProgress?.jobId) return;
    setCancelPending(true);
    setScanError(null);
    try {
      await cancelScan(scanProgress.jobId);
    } catch (error) {
      setScanError(readableApiError(error, 'The scan could not be cancelled. Check whether it has already finished.'));
      setCancelPending(false);
    }
  }, [scanProgress]);

  return (
    <div className="app-shell">
      <aside className="sidebar" aria-label="Application navigation">
        <a className="brand" href="#/dashboard" aria-label="ShieldPlus overview">
          <img src="/shield-doodle.svg" alt="" width="40" height="44" />
          <span><strong>ShieldPlus</strong><small>Local-first security</small></span>
        </a>
        <nav className="desktop-nav" aria-label="Primary">
          {groups.map((group) => (
            <section className="nav-group" key={group} aria-label={group}>
              <h2>{group}</h2>
              {screens.filter((screen) => screen.group === group).map((screen) => (
                <a key={screen.id} href={`#/${screen.id}`} aria-current={active === screen.id ? 'page' : undefined}>
                  {screen.title}
                </a>
              ))}
            </section>
          ))}
        </nav>
        <p className="sidebar-note"><span className="dot" aria-hidden="true" /> Local scan foundation</p>
      </aside>

      <main className="main-shell">
        <header className="topbar">
          <div className="mobile-navigation">
            <label className="sr-only" htmlFor="screen-picker">Go to screen</label>
            <select id="screen-picker" value={active} onChange={(event) => { window.location.hash = `/${event.target.value}`; }}>
              {screens.map((screen) => <option key={screen.id} value={screen.id}>{screen.group} · {screen.title}</option>)}
            </select>
          </div>
          <div className="crumbs" aria-label="Breadcrumb"><span>ShieldPlus</span><span aria-hidden="true">/</span><strong>{activeScreen.title}</strong></div>
          <span className={`bridge-indicator ${bridgeState}`} aria-live="polite">
            {bridgeState === 'connected' ? 'Native backend connected' : bridgeState === 'browser' ? 'Browser preview' : bridgeState === 'disconnected' ? 'Backend disconnected' : 'Checking shell'}
          </span>
        </header>

        <div className="page-content" key={active}>
          <div className="page-heading">
            <p className="section-label">{activeScreen.group}</p>
            <h1>{activeScreen.title}</h1>
            <p className="lede">{activeScreen.summary}</p>
          </div>

          {active === 'dashboard' ? (
            <Dashboard status={nativeStatus} bridgeState={bridgeState} />
          ) : active === 'quick-scan' ? (
            <QuickScanPage
              bridgeState={bridgeState}
              status={nativeStatus}
              progress={scanProgress}
              report={scanReport ?? lastScan}
              isCurrentReport={scanReport !== null}
              pending={scanPending}
              cancelPending={cancelPending}
              error={scanError}
              onStart={runQuickScan}
              onCancel={stopQuickScan}
            />
          ) : active === 'scan-progress' ? (
            <ScanProgressPage progress={scanProgress} pending={scanPending} cancelPending={cancelPending} error={scanError} onCancel={stopQuickScan} />
          ) : active === 'scan-results' ? (
            scanReport || lastScan ? <ScanReportView report={scanReport ?? lastScan!} isCurrent={scanReport !== null} /> : (
              <section className="empty-panel" aria-labelledby="results-empty-title">
                <h2 id="results-empty-title">No saved scan result yet</h2>
                <p>Completed Quick Scan reports are stored in this app's local data folder. Start a scan after the native backend confirms that ClamAV is usable.</p>
                <a className="button-primary" href="#/quick-scan">Open Quick Scan</a>
              </section>
            )
          ) : active === 'settings' ? (
            <Settings theme={theme} onThemeChange={setTheme} />
          ) : (
            <CapabilityPage screen={activeScreen} />
          )}

          <footer className="page-footer">
            <span>ShieldPlus Sprint 1 · local scan foundation</span>
            <span>Quick Scan reports are stored locally. Background service, verified YARA-X rules, and complete protection are unavailable.</span>
          </footer>
        </div>
      </main>
    </div>
  );
}

function Dashboard({ status, bridgeState }: { status: RuntimeStatus | null; bridgeState: 'checking' | 'connected' | 'browser' | 'disconnected' }) {
  const protection = status?.protection;
  const clamav = status?.clamav;
  const service = status?.windowsService;
  return (
    <div className="dashboard-stack">
      <section className="status-panel" aria-labelledby="protection-state-title">
        <div className="status-copy">
          <span className="state-chip unknown"><span className="state-mark" aria-hidden="true">?</span>Protection · {engineStateLabel(protection?.state ?? 'unknown')}</span>
          <h2 id="protection-state-title">Complete protection is unavailable</h2>
          <p>{protection?.reason ?? (bridgeState === 'connected' ? 'Backend status is being loaded.' : 'No native security status is available in this browser preview.')}</p>
          <p className="source-line">Source: {bridgeState === 'connected' ? 'local Rust backend' : bridgeState === 'disconnected' ? 'native backend connection failed' : 'browser preview'} · Microsoft Defender is not inspected or changed</p>
        </div>
        <img className="status-illustration" src="/shield-doodle.svg" alt="" width="112" height="124" />
      </section>

      <section className="fact-row" aria-label="Foundation status">
        <article className="fact-card">
            <span className="fact-label">ClamAV engine</span>
            <strong>{clamav ? engineStateLabel(clamav.state) : 'Status unavailable'}</strong>
            <p>{clamav?.reason ?? 'Connect the native desktop shell to read engine status.'}{clamav?.version ? ` Engine ${clamav.version}.` : ''}</p>
        </article>
        <article className="fact-card">
          <span className="fact-label">Windows service</span>
            <strong>{service ? engineStateLabel(service.state) : 'Status unavailable'}</strong>
            <p>{service?.reason ?? 'Connect the native desktop shell to read service status.'}</p>
        </article>
        <article className="fact-card">
          <span className="fact-label">Microsoft Defender</span>
          <strong>Not inspected or changed</strong>
          <p>ShieldPlus does not query or alter Windows Security settings.</p>
        </article>
      </section>

      <section className="action-section" aria-labelledby="next-actions-title">
        <div className="section-heading-row">
          <div><p className="section-label">Continue</p><h2 id="next-actions-title">Explore the foundation</h2></div>
          <span className="demo-tag">Local backend slice</span>
        </div>
        <div className="action-row">
          <a className="action-card" href="#/quick-scan"><strong>Open Quick Scan</strong><span>ClamAV runs only when its native engine is configured.</span></a>
          <a className="action-card" href="#/protection"><strong>Review protection status</strong><span>YARA-X rules and background service are unavailable.</span></a>
          <a className="action-card" href="#/settings"><strong>Set appearance</strong><span>Theme preference is saved locally in this app.</span></a>
        </div>
      </section>
    </div>
  );
}

function CapabilityPage({ screen }: { screen: (typeof screens)[number] }) {
  return (
    <div className="content-stack">
      <section className="notice-panel" aria-labelledby="capability-state-title">
        <span className={`state-chip ${screen.state === 'Unknown' ? 'unknown' : screen.state === 'Empty' ? 'empty' : 'planned'}`}>
          <span className="state-mark" aria-hidden="true">{screen.state === 'Empty' ? '—' : '·'}</span>{screen.state}
        </span>
        <h2 id="capability-state-title">{screen.title}</h2>
        <p>{screen.detail}</p>
        <p className="source-line">Source: local capability status · not connected to a production service</p>
      </section>

      {screen.id === 'full-scan' || screen.id === 'custom-scan' ? (
        <section className="detail-panel" aria-labelledby="scan-scope-title">
          <div><p className="section-label">Intended journey</p><h2 id="scan-scope-title">Review before any scan</h2></div>
          <ul className="plain-list">
            <li>Scope and excluded locations would be listed first.</li>
            <li>Coverage and engine availability would be confirmed.</li>
            <li>Cancel and access-denied outcomes would remain visible.</li>
          </ul>
          <p className="inline-warning">This scan mode is not implemented in the current backend slice.</p>
          <a className="button-primary" href="#/scan-progress">Open progress design</a>
        </section>
      ) : null}

      {screen.id === 'quarantine' || screen.id === 'activity' || screen.id === 'notifications' ? (
        <section className="empty-panel" aria-labelledby="empty-title">
          <div className="empty-mark" aria-hidden="true">—</div>
          <h2 id="empty-title">Nothing to show yet</h2>
          <p>No security records are connected to this shell. No files or system settings were changed.</p>
        </section>
      ) : null}

      {screen.id === 'welcome' ? (
        <section className="detail-panel">
          <p className="inline-warning">ShieldPlus is a design and engineering foundation. No protection is active.</p>
          <a className="button-primary" href="#/dashboard">Continue to overview</a>
        </section>
      ) : null}

      {!['quick-scan', 'full-scan', 'custom-scan', 'scan-progress', 'scan-results', 'quarantine', 'activity', 'notifications', 'welcome'].includes(screen.id) ? (
        <section className="detail-panel">
          <p className="section-label">Capability boundary</p>
          <p>Nothing is being monitored, blocked, updated, deleted, or sent to a network service from this screen.</p>
          <a className="text-link" href="#/dashboard">Return to verified foundation status</a>
        </section>
      ) : null}
    </div>
  );
}

function Settings({ theme, onThemeChange }: { theme: ThemeChoice; onThemeChange: (choice: ThemeChoice) => void }) {
  return (
    <div className="content-stack">
      <section className="detail-panel" aria-labelledby="appearance-title">
        <div><p className="section-label">Appearance</p><h2 id="appearance-title">Choose a theme</h2></div>
        <p>Saved on this device by the desktop shell. No account or sync is used.</p>
        <label className="field-label" htmlFor="theme-choice">Application theme</label>
        <select className="theme-select" id="theme-choice" value={theme} onChange={(event) => onThemeChange(event.target.value as ThemeChoice)}>
          <option value="system">Use system setting</option>
          <option value="light">Light</option>
          <option value="dark">Dark</option>
        </select>
      </section>
      <section className="notice-panel compact">
        <span className="state-chip planned">Other settings · Not implemented</span>
        <p>Protection, update, network, and notification preferences are not connected to the local backend.</p>
      </section>
    </div>
  );
}

function QuickScanPage({
  bridgeState, status, progress, report, isCurrentReport, pending, cancelPending, error, onStart, onCancel,
}: {
  bridgeState: 'checking' | 'connected' | 'browser' | 'disconnected';
  status: RuntimeStatus | null;
  progress: ScanProgress | null;
  report: ScanReport | null;
  isCurrentReport: boolean;
  pending: boolean;
  cancelPending: boolean;
  error: string | null;
  onStart: () => void;
  onCancel: () => void;
}) {
  const clamav = status?.clamav;
  const canStart = bridgeState === 'connected' && (clamav?.state === 'available' || clamav?.state === 'stale') && !pending;
  const fallback = bridgeState === 'browser'
    ? 'Open ShieldPlus in its native desktop window to scan local files.'
    : bridgeState === 'disconnected'
      ? 'Reconnect the desktop shell, then retry the scan.'
      : bridgeState === 'checking'
        ? 'Waiting for the native backend status.'
        : clamav?.reason ?? 'ClamAV is not available in this installation.';

  return (
    <div className="content-stack">
      <section className="detail-panel" aria-labelledby="quick-scan-scope-title">
        <h2 id="quick-scan-scope-title">Scan scope</h2>
        <p>Quick Scan checks the current user’s Downloads and Desktop folders, the temporary directory, and the Windows startup folders. Inaccessible or missing targets remain visible as errors; they are never counted as clean.</p>
        {clamav?.state === 'stale' ? <p className="inline-warning">The signature database is stale. A detection can still be reported, but a clean verdict is unavailable.</p> : null}
        {status?.yaraX.state !== 'available' ? <p className="inline-warning">YARA-X has no verified production rule bundle. Complete scan verdicts will remain Unknown.</p> : null}
        <p className="source-line">Engine: {clamav ? engineStateLabel(clamav.state) : 'not connected'}{clamav?.version ? ` · ${clamav.version}` : ''}{clamav?.signatureVersion ? ` · signature ${clamav.signatureVersion}` : ''}</p>
        <div className="scan-controls">
          <button className="button-primary" type="button" disabled={!canStart} onClick={onStart}>
            {pending ? 'Starting scan…' : 'Start Quick Scan'}
          </button>
          {pending && progress?.status === 'running' ? (
            <button className="button-secondary" type="button" disabled={cancelPending} onClick={onCancel}>
              {cancelPending ? 'Requesting cancellation…' : 'Cancel scan'}
            </button>
          ) : null}
        </div>
        {!canStart && !pending ? <p className="source-line">{fallback}</p> : null}
      </section>

      {error ? <section className="request-error" role="alert"><strong>Scan request failed</strong><p>{error}</p></section> : null}

      {pending ? (
        <section className="detail-panel scan-runtime" aria-labelledby="scan-running-title">
          <h2 id="scan-running-title">Scan in progress</h2>
          <progress aria-label="Scanning files; total is not known" />
          <p className="scan-counts" role="status" aria-live="polite">
            {progress ? `${progress.scannedFiles} scanned · ${progress.skippedFiles} skipped · ${progress.detectedFiles} detected · ${progress.errorFiles} errors` : 'Waiting for the first scan update.'}
          </p>
          {progress?.currentPath ? <p className="scan-path"><span>Current item</span><code>{progress.currentPath}</code></p> : null}
        </section>
      ) : null}

      {report ? <ScanReportView report={report} isCurrent={isCurrentReport} /> : !pending ? (
        <section className="empty-panel" aria-labelledby="scan-empty-title">
          <h2 id="scan-empty-title">No saved scan result yet</h2>
          <p>Start a Quick Scan when the native backend reports a usable ClamAV engine. Completed reports are stored on this device in the app's local data folder.</p>
        </section>
      ) : null}
    </div>
  );
}

function ScanReportView({ report, isCurrent }: { report: ScanReport; isCurrent: boolean }) {
  const title = report.verdict === 'detected'
    ? 'Detection reported'
    : report.verdict === 'clean'
      ? 'No detection in covered files'
      : 'Scan result is unknown';
  const stateClass = report.verdict === 'detected' ? 'planned' : report.verdict === 'clean' ? 'empty' : 'unknown';
  return (
    <section className="detail-panel scan-result" aria-labelledby="scan-report-title">
      <span className={`state-chip ${stateClass}`}>{title} · {scanStatusLabel(report.status)}</span>
      <h2 id="scan-report-title">{isCurrent ? 'This scan' : 'Latest saved scan result'}</h2>
      <p className="scan-counts">{report.scannedFiles} scanned · {report.skippedFiles} skipped · {report.detectedFiles} detected · {report.errorFiles} errors</p>
      <dl className="engine-results">
        <div><dt>ClamAV</dt><dd>{engineStateLabel(report.clamav)}{report.engineVersion ? ` · ${report.engineVersion}` : ''}</dd></div>
        <div><dt>YARA-X</dt><dd>{engineStateLabel(report.yaraX)}</dd></div>
        <div><dt>Signature generation</dt><dd>{report.signatureVersion ?? 'Unavailable'}{report.signatureBuiltAtUnixSeconds ? ` · built ${new Date(report.signatureBuiltAtUnixSeconds * 1000).toLocaleString()}` : ''}</dd></div>
      </dl>
      <div className="scan-targets"><strong>Targets</strong><ul>{report.targets.map((target) => <li key={target}><code>{target}</code></li>)}</ul></div>
      {report.findings.length ? (
        <div className="scan-findings"><h3>Findings</h3><ul>{report.findings.map((finding, index) => <li key={`${finding.path}-${finding.signature}-${index}`}><strong>{finding.signature}</strong><span>{finding.engine === 'clamAv' ? 'ClamAV' : 'YARA-X'}</span><code>{finding.path}</code></li>)}</ul></div>
      ) : <p>No findings were returned. The {report.verdict} verdict reflects the configured engine results and scan coverage.</p>}
      {report.issues.length ? (
        <div className="scan-issues" aria-labelledby="scan-issues-title">
          <h3 id="scan-issues-title">Items needing review</h3>
          <ul>{report.issues.map((issue, index) => <li key={`${issue.kind}-${issue.path ?? 'target'}-${index}`}>
            <strong className={issue.kind === 'error' ? 'issue-error' : 'issue-skipped'}>{issue.kind === 'error' ? 'Error' : 'Skipped'}</strong>
            {issue.path ? <code>{issue.path}</code> : null}
            <span>{issue.reason}</span>
          </li>)}</ul>
        </div>
      ) : null}
      <nav className="scan-links" aria-label="Scan navigation">
        <a className="text-link" href="#/quick-scan">Back to Quick Scan</a>
        <a className="text-link" href="#/scan-progress">Review scan progress</a>
      </nav>
    </section>
  );
}

function ScanProgressPage({ progress, pending, cancelPending, error, onCancel }: {
  progress: ScanProgress | null;
  pending: boolean;
  cancelPending: boolean;
  error: string | null;
  onCancel: () => void;
}) {
  const running = pending && progress?.status === 'running';
  return (
    <div className="content-stack">
      {error ? <section className="request-error" role="alert"><strong>Scan request failed</strong><p>{error}</p></section> : null}
      {progress ? (
        <section className="detail-panel scan-runtime" aria-labelledby="progress-title">
          <span className={`state-chip ${running ? 'unknown' : progress.status === 'completed' ? 'empty' : 'planned'}`}>Scan · {scanStatusLabel(progress.status)}</span>
          <h2 id="progress-title">{running ? 'Scan in progress' : 'Most recent scan update'}</h2>
          {running ? <progress aria-label="Scanning files; total is not known" /> : null}
          <p className="scan-counts" role="status" aria-live="polite">{progress.scannedFiles} scanned · {progress.skippedFiles} skipped · {progress.detectedFiles} detected · {progress.errorFiles} errors</p>
          {running && progress.currentPath ? <p className="scan-path"><span>Current item</span><code>{progress.currentPath}</code></p> : null}
          <div className="scan-controls">
            {running ? <button className="button-secondary" type="button" disabled={cancelPending} onClick={onCancel}>{cancelPending ? 'Requesting cancellation…' : 'Cancel scan'}</button> : null}
            <a className="text-link" href="#/scan-results">Open scan results</a>
          </div>
        </section>
      ) : !pending ? (
        <section className="empty-panel" aria-labelledby="progress-empty-title">
          <h2 id="progress-empty-title">No active or recent scan progress</h2>
          <p>Progress appears here only while a Quick Scan is processing files in the native backend.</p>
          <a className="button-primary" href="#/quick-scan">Open Quick Scan</a>
        </section>
      ) : (
        <section className="detail-panel scan-runtime" aria-live="polite">
          <h2>Starting scan</h2>
          <progress aria-label="Waiting for the scan worker" />
          <p>Waiting for the first backend progress update.</p>
        </section>
      )}
    </div>
  );
}

function engineStateLabel(state: string): string {
  return state === 'notImplemented' ? 'Not implemented' : state.charAt(0).toUpperCase() + state.slice(1);
}

function scanStatusLabel(status: ScanReport['status']): string {
  return status === 'completed' ? 'completed' : status === 'partial' ? 'partial coverage' : status === 'cancelled' ? 'cancelled' : status === 'failed' ? 'failed' : 'running';
}

