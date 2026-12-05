import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import type { ScanReport } from './api';
import { ScanReportView } from './ScanReportView';

describe('scan evidence', () => {
  it('shows recorded provenance and separates outdated and unavailable checks', () => {
    const report: ScanReport = {
      jobId: 'scan-fixture',
      status: 'partial',
      verdict: 'unknown',
      clamav: 'stale',
      yaraX: 'unavailable',
      engineVersion: '1.5.3',
      signatureVersion: 123,
      signatureBuiltAtUnixSeconds: 1_764_000_000,
      targets: [],
      scannedFiles: 1,
      skippedFiles: 1,
      detectedFiles: 0,
      errorFiles: 0,
      findings: [],
      issues: [],
    };
    const html = renderToStaticMarkup(createElement(ScanReportView, { report }));
    expect(html).toContain('Coverage incomplete');
    expect(html).toContain('Definitions outdated');
    expect(html).toContain('Version 1.5.3');
    expect(html).toContain('Definitions #123');
    expect(html).toContain('Unavailable');
    expect(html).toContain('Rule bundle not recorded');
    expect(html).not.toContain('No threats found');
  });
});
