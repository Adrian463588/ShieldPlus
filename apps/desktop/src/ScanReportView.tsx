import type { ScanJobStatus, ScanReport } from './api';

export function ScanReportView({ report, isCurrent, heading, showNavigation = true }: {
  report: ScanReport;
  isCurrent: boolean;
  heading?: string;
  showNavigation?: boolean;
}) {
  const title = report.verdict === 'detected'
    ? 'Detection reported'
    : report.verdict === 'clean'
      ? 'No detection in covered files'
      : 'Scan result is unknown';
  const stateClass = report.verdict === 'detected' ? 'planned' : report.verdict === 'clean' ? 'empty' : 'unknown';
  return (
    <section className="detail-panel scan-result" aria-labelledby="scan-report-title">
      <span className={`state-chip ${stateClass}`}>{title} · {scanStatusLabel(report.status)}</span>
      <h2 id="scan-report-title">{heading ?? (isCurrent ? 'This scan' : 'Latest saved scan result')}</h2>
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
      {showNavigation ? (
        <nav className="scan-links" aria-label="Scan navigation">
          <a className="text-link" href="#/quick-scan">Back to Quick Scan</a>
          <a className="text-link" href="#/scan-progress">Review scan progress</a>
        </nav>
      ) : null}
    </section>
  );
}

export function engineStateLabel(state: string): string {
  return state === 'notImplemented' ? 'Not implemented' : state.charAt(0).toUpperCase() + state.slice(1);
}

export function scanStatusLabel(status: ScanJobStatus): string {
  return status === 'completed' ? 'completed' : status === 'partial' ? 'partial coverage' : status === 'cancelled' ? 'cancelled' : status === 'failed' ? 'failed' : 'running';
}
