import { beforeEach, describe, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import {
  cancelScan,
  getLastScan,
  getProtectionOverview,
  getRuntimeStatus,
  getScanHistory,
  getScanReport,
  startQuickScan,
  startScan,
} from './api';

const invokeMock = vi.mocked(invoke);

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
  isTauri: () => false,
  Channel: class {
    onmessage: ((message: unknown) => void) | undefined;

    constructor(onmessage?: (message: unknown) => void) {
      this.onmessage = onmessage;
    }
  },
}));

describe('typed desktop API', () => {
  beforeEach(() => invokeMock.mockReset());

  it('requests actual runtime status, protection overview, and latest report', async () => {
    invokeMock.mockResolvedValue({} as never);

    await getRuntimeStatus();
    await getLastScan();
    await getProtectionOverview();

    expect(invokeMock).toHaveBeenNthCalledWith(1, 'get_runtime_status');
    expect(invokeMock).toHaveBeenNthCalledWith(2, 'get_last_scan');
    expect(invokeMock).toHaveBeenNthCalledWith(3, 'get_protection_overview');
  });

  it('passes typed scan request and progress channel through start_scan and start_quick_scan', async () => {
    const report = { jobId: 'quick-1', verdict: 'unknown' };
    const onProgress = vi.fn();
    invokeMock.mockResolvedValue(report as never);

    const r1 = await startQuickScan(onProgress);
    const r2 = await startScan({ mode: 'custom', targets: ['C:\\test'], useSmartCache: true }, onProgress);

    expect(invokeMock).toHaveBeenNthCalledWith(
      1,
      'start_quick_scan',
      expect.objectContaining({ onProgress: expect.any(Object) }),
    );
    expect(invokeMock).toHaveBeenNthCalledWith(
      2,
      'start_scan',
      expect.objectContaining({
        request: { mode: 'custom', targets: ['C:\\test'], useSmartCache: true },
        onProgress: expect.any(Object),
      }),
    );
    expect(r1).toBe(report);
    expect(r2).toBe(report);
  });

  it('cancels only the identified running job and loads history/reports cleanly', async () => {
    invokeMock.mockResolvedValue(undefined as never);
    await cancelScan('quick-7');
    expect(invokeMock).toHaveBeenCalledWith('cancel_scan', { jobId: 'quick-7' });

    const history = { entries: [], page: 2, hasMore: false };
    const report = { jobId: 'quick-7', verdict: 'unknown' };
    invokeMock.mockResolvedValueOnce(history as never).mockResolvedValueOnce(report as never);

    await getScanHistory(2);
    await getScanReport('quick-7');

    expect(invokeMock).toHaveBeenNthCalledWith(2, 'get_scan_history', { page: 2 });
    expect(invokeMock).toHaveBeenNthCalledWith(3, 'get_scan_report', { jobId: 'quick-7' });
  });
});
