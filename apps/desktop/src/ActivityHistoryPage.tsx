import { useEffect, useState } from 'react';
import { isTauri } from '@tauri-apps/api/core';
import { getScanHistory, getScanReport, readableApiError, type ScanHistoryPage, type ScanReport } from './api';
import { ScanReportView, scanStatusLabel } from './ScanReportView';

export function ActivityHistoryPage() {
  const [page, setPage] = useState(0);
  const [refresh, setRefresh] = useState(0);
  const [reportRefresh, setReportRefresh] = useState(0);
  const [history, setHistory] = useState<ScanHistoryPage | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [selectedReport, setSelectedReport] = useState<ScanReport | null>(null);
  const [reportLoading, setReportLoading] = useState(false);
  const [reportError, setReportError] = useState<string | null>(null);

  useEffect(() => {
    if (!isTauri()) return;
    let active = true;
    getScanHistory(page)
      .then((result) => { if (active) setHistory(result); })
      .catch((reason: unknown) => {
        if (active) setError(readableApiError(reason, 'Saved scan history could not be loaded.'));
      })
      .finally(() => { if (active) setLoading(false); });
    return () => { active = false; };
  }, [page, refresh]);

  useEffect(() => {
    if (!isTauri() || !selectedId) return;
    let active = true;
    getScanReport(selectedId)
      .then((report) => {
        if (active && report) setSelectedReport(report);
        else if (active) setReportError('This saved report is no longer available. Refresh the history and try again.');
      })
      .catch((reason: unknown) => {
        if (active) setReportError(readableApiError(reason, 'The saved scan report could not be loaded.'));
      })
      .finally(() => { if (active) setReportLoading(false); });
    return () => { active = false; };
  }, [selectedId, reportRefresh]);

  if (!isTauri()) {
    return (
      <section className="notice-panel" aria-labelledby="history-native-title">
        <span className="state-chip unknown">Native desktop required</span>
        <h2 id="history-native-title">Local scan history is unavailable in browser preview</h2>
        <p>Open ShieldPlus in its native desktop window to read reports stored by the Rust backend.</p>
      </section>
    );
  }

  function toggleReport(jobId: string) {
    if (selectedId === jobId) {
      setSelectedId(null);
      setSelectedReport(null);
      setReportError(null);
      setReportLoading(false);
      return;
    }
    if (reportLoading) return;
    setSelectedReport(null);
    setReportError(null);
    setReportLoading(true);
    setSelectedId(jobId);
  }

  function changePage(nextPage: number) {
    setLoading(true);
    setError(null);
    setSelectedId(null);
    setSelectedReport(null);
    setReportError(null);
    setReportLoading(false);
    setPage(nextPage);
  }

  function retryHistory() {
    setLoading(true);
    setError(null);
    setRefresh((value) => value + 1);
  }

  return (
    <div className="content-stack">
      <section className="detail-panel history-panel" aria-labelledby="history-title" aria-busy={loading}>
        <div className="section-heading-row">
          <div>
            <h2 id="history-title">Saved Quick Scan reports</h2>
            <p>Reports are stored locally. Zero detections do not prove every file is safe.</p>
          </div>
          <span className="source-line">Page {page + 1}</span>
        </div>

        {loading ? (
          <div className="history-skeleton-list" role="status" aria-live="polite">
            <span className="sr-only">Loading saved scan history</span>
            <div className="history-skeleton" aria-hidden="true" />
            <div className="history-skeleton" aria-hidden="true" />
            <div className="history-skeleton" aria-hidden="true" />
          </div>
        ) : error ? (
          <section className="request-error" role="alert">
            <strong>Scan history is unavailable</strong>
            <p>{error}</p>
            <button className="button-secondary" type="button" onClick={retryHistory}>Retry</button>
          </section>
        ) : history?.entries.length ? (
          <>
            <ul className="history-list" aria-label="Saved Quick Scan reports">
              {history.entries.map((entry) => {
                const date = new Date(entry.endedAtUnixSeconds * 1000);
                const timeLabel = Number.isNaN(date.valueOf()) ? 'Time unavailable' : date.toLocaleString();
                const modeLabel = entry.mode === 'quick' ? 'Quick Scan' : 'Scan';
                return (
                  <li className="history-row" key={entry.jobId}>
                    <div className="history-job">
                      <strong>{modeLabel}</strong>
                      <time dateTime={Number.isNaN(date.valueOf()) ? undefined : date.toISOString()}>{timeLabel}</time>
                    </div>
                    <div className="history-status">
                      <span className="state-chip unknown">{scanStatusLabel(entry.status)}</span>
                      <span>{entry.detectedFiles} detections reported</span>
                    </div>
                    <p className="history-counts">
                      {entry.scannedFiles} scanned · {entry.skippedFiles} skipped · {entry.errorFiles} errors
                    </p>
                    <button
                      className="button-secondary history-open"
                      type="button"
                      aria-expanded={selectedId === entry.jobId}
                      disabled={reportLoading && selectedId !== entry.jobId}
                      onClick={() => toggleReport(entry.jobId)}
                    >
                      {reportLoading && selectedId === entry.jobId ? 'Loading report…' : selectedId === entry.jobId ? 'Close report' : 'Open report'}
                    </button>
                  </li>
                );
              })}
            </ul>
            <div className="history-pagination">
              <span>Showing a bounded page of locally stored Quick Scan reports</span>
              <div className="scan-controls">
                <button className="button-secondary" type="button" disabled={loading || page === 0} onClick={() => changePage(page - 1)}>Previous</button>
                <button className="button-secondary" type="button" disabled={loading || !history.hasMore} onClick={() => changePage(page + 1)}>Next</button>
              </div>
            </div>
          </>
        ) : (
          <section className="history-empty" aria-labelledby="history-empty-title">
            <h3 id="history-empty-title">No saved Quick Scan reports</h3>
            <p>Completed or interrupted Quick Scans will appear here after the local backend stores their reports.</p>
            <a className="button-primary" href="#/quick-scan">Open Quick Scan</a>
          </section>
        )}
      </section>

      {reportLoading ? (
        <section className="detail-panel" role="status" aria-live="polite"><h2>Loading saved report</h2><p>Reading the selected report from local storage.</p></section>
      ) : null}
      {reportError ? <section className="request-error" role="alert"><strong>Saved report is unavailable</strong><p>{reportError}</p><button className="button-secondary" type="button" disabled={reportLoading} onClick={() => { setReportLoading(true); setReportError(null); setReportRefresh((value) => value + 1); }}>Retry report</button></section> : null}
      {selectedReport ? <ScanReportView report={selectedReport} isCurrent={false} heading="Saved scan report" showNavigation={false} /> : null}
    </div>
  );
}
