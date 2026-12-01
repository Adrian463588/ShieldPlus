import { beforeEach, describe, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { cancelScan, getLastScan, getRuntimeStatus, getScanHistory, getScanReport, startQuickScan } from './api';

const invokeMock = vi.mocked(invoke);

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
  Channel: class {
    onmessage: ((message: unknown) => void) | undefined;

    constructor(onmessage?: (message: unknown) => void) {
      this.onmessage = onmessage;
    }
  },
}));

describe('typed desktop API', () => {
  beforeEach(() => invokeMock.mockReset());

  it('requests actual runtime status and the latest backend report', async () => {
    invokeMock.mockResolvedValue({} as never);

    await getRuntimeStatus();
    await getLastScan();

    expect(invokeMock).toHaveBeenNthCalledWith(1, 'get_runtime_status');
    expect(invokeMock).toHaveBeenNthCalledWith(2, 'get_last_scan');
  });

  it('passes a typed progress channel and the returned report through the scan command', async () => {
    const report = { jobId: 'quick-1', verdict: 'unknown' };
    const onProgress = vi.fn();
    invokeMock.mockResolvedValue(report as never);

    const result = await startQuickScan(onProgress);
    const [, args] = invokeMock.mock.calls[0] as unknown as [string, { onProgress: { onmessage: unknown } }];

    expect(invokeMock).toHaveBeenCalledWith('start_quick_scan', expect.objectContaining({ onProgress: expect.any(Object) }));
    expect(args.onProgress.onmessage).toBe(onProgress);
    expect(result).toBe(report);
  });

  it('cancels only the identified running job', async () => {
    invokeMock.mockResolvedValue(undefined as never);

    await cancelScan('quick-7');

    expect(invokeMock).toHaveBeenCalledWith('cancel_scan', { jobId: 'quick-7' });
  });

  it('requests a bounded persisted history page and a report by saved job ID', async () => {
    const history = { entries: [], page: 2, hasMore: false };
    const report = { jobId: 'quick-7', verdict: 'unknown' };
    invokeMock.mockResolvedValueOnce(history as never).mockResolvedValueOnce(report as never);

    await getScanHistory(2);
    await getScanReport('quick-7');

    expect(invokeMock).toHaveBeenNthCalledWith(1, 'get_scan_history', { page: 2 });
    expect(invokeMock).toHaveBeenNthCalledWith(2, 'get_scan_report', { jobId: 'quick-7' });
  });
});
