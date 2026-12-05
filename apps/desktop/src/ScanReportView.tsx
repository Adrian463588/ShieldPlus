import type { EngineOutcome, ScanJobStatus, ScanReport } from './api';
import { formatUnixTime } from './views/format';

const engineOutcomeLabels: Record<EngineOutcome, string> = {
  clean: 'No matches',
  detected: 'Match found',
  partial: 'Partial coverage',
  stale: 'Definitions outdated',
  unavailable: 'Unavailable',
  error: 'Check failed',
};

export function scanStatusLabel(status: ScanJobStatus): string {
  switch (status) {
    case 'completed':
      return 'Completed';
    case 'partial':
      return 'Partial coverage';
    case 'cancelled':
      return 'Cancelled';
    case 'failed':
      return 'Failed';
    case 'paused':
      return 'Paused';
    case 'pausing':
      return 'Pausing';
    case 'resuming':
      return 'Resuming';
    case 'cancelling':
      return 'Cancelling';
    case 'preparing':
      return 'Preparing';
    case 'queued':
      return 'Queued';
    case 'running':
      return 'Scanning';
  }
}

export function ScanReportView({
  report,
  heading,
  onQuarantine,
  onExport,
}: {
  report: ScanReport;
  heading?: string;
  onQuarantine?: (path: string, signature: string) => void;
  onExport?: (jobId: string) => void;
}) {
  const verdictLabel =
    report.verdict === 'detected'
      ? 'Threat detected'
      : report.verdict === 'clean'
        ? 'No threats found'
        : 'Coverage incomplete';
  const badgeClass =
    report.verdict === 'detected'
      ? 'badge badge-danger'
      : report.verdict === 'clean'
        ? 'badge badge-healthy'
        : 'badge badge-warning';

  return (
    <section className="surface-panel" aria-labelledby="scan-report-title">
      <div className="panel-header">
        <div>
          <h2 id="scan-report-title" className="panel-title">
            {heading ?? 'Scan summary'}
          </h2>
          <p className="muted-note">
            {report.scannedFiles.toLocaleString()} checked · {(report.cachedFiles ?? 0).toLocaleString()} cached ·{' '}
            {report.skippedFiles.toLocaleString()} skipped · {report.detectedFiles.toLocaleString()} threats ·{' '}
            {(report.quarantinedFiles ?? 0).toLocaleString()} quarantined · {report.errorFiles.toLocaleString()} errors
          </p>
        </div>
        <div className="row-actions">
          <span className={badgeClass}>
            {verdictLabel} · {scanStatusLabel(report.status)}
          </span>
          {onExport ? (
            <button
              type="button"
              className="btn btn-compact"
              onClick={() => onExport(report.jobId)}
            >
              Export report
            </button>
          ) : null}
        </div>
      </div>

      <div className="kv-list" style={{ marginBottom: 12 }}>
        <div className="kv-key">Finished</div>
        <div className="kv-val">{formatUnixTime(report.endedAtUnixSeconds)}</div>
        <div className="kv-key">Requested locations</div>
        <div className="kv-val">
          {report.targets.length > 0 ? report.targets.join(', ') : 'None'}
        </div>
      </div>

      <h3 className="section-heading">Engine coverage</h3>
      <dl className="kv-list scan-engine-summary">
        <dt className="kv-key">ClamAV</dt>
        <dd className="kv-val">
          <strong>{engineOutcomeLabels[report.clamav]}</strong>
          <div className="muted-note">
            {report.engineVersion ? `Version ${report.engineVersion}` : 'Version not recorded'}
            {' · '}
            {report.signatureVersion != null ? `Definitions #${report.signatureVersion}` : 'Definitions not recorded'}
            {report.signatureBuiltAtUnixSeconds ? ` · Built ${formatUnixTime(report.signatureBuiltAtUnixSeconds)}` : ''}
          </div>
        </dd>
        <dt className="kv-key">YARA-X</dt>
        <dd className="kv-val">
          <strong>{engineOutcomeLabels[report.yaraX]}</strong>
          <div className="muted-note">
            {report.yaraGeneration ? `Rule bundle ${report.yaraGeneration}` : 'Rule bundle not recorded'}
          </div>
        </dd>
      </dl>

      {report.findings.length > 0 ? (
        <div className="table-wrap" style={{ marginTop: 12 }}>
          <table className="data-table">
            <thead>
              <tr>
                <th>Detection</th>
                <th>Engine</th>
                <th>File path</th>
                {onQuarantine ? <th>Action</th> : null}
              </tr>
            </thead>
            <tbody>
              {report.findings.map((finding, index) => (
                <tr key={`${finding.path}-${finding.signature}-${index}`}>
                  <td>
                    <strong>{finding.signature}</strong>
                  </td>
                  <td>{finding.engine === 'clamAv' ? 'ClamAV' : 'YARA-X'}</td>
                  <td>
                    <code>{finding.path}</code>
                  </td>
                  {onQuarantine ? (
                    <td>
                      <button
                        type="button"
                        className="btn btn-compact btn-primary"
                        onClick={() => onQuarantine(finding.path, finding.signature)}
                      >
                        Quarantine
                      </button>
                    </td>
                  ) : null}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : (
        <p className="muted-note">
          {report.verdict === 'clean'
            ? 'All covered files passed active checks with no matches.'
            : 'No matches were recorded. Review engine coverage and any skipped items.'}
        </p>
      )}

      {report.issues.length > 0 ? (
        <div style={{ marginTop: 14 }}>
          <h3 className="section-heading">Skipped or incomplete items</h3>
          <div className="table-wrap">
            <table className="data-table">
              <thead>
                <tr>
                  <th>Status</th>
                  <th>Path</th>
                  <th>Reason</th>
                </tr>
              </thead>
              <tbody>
                {report.issues.map((issue, idx) => (
                  <tr key={`${issue.kind}-${idx}`}>
                    <td>
                      <span
                        className={
                          issue.kind === 'error' ? 'badge badge-danger' : 'badge badge-warning'
                        }
                      >
                        {issue.kind === 'error' ? 'Error' : 'Skipped'}
                      </span>
                    </td>
                    <td>{issue.path ? <code>{issue.path}</code> : '—'}</td>
                    <td>{issue.reason}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      ) : null}
    </section>
  );
}
