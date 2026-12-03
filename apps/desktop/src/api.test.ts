import { beforeEach, describe, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import {
  applyFirewallRule,
  assistantChat,
  assistantExecuteAction,
  cancelScan,
  checkUpdates,
  deleteFirewallRule,
  emptyRecycleBin,
  enableFirewallProfile,
  getActiveScans,
  getAdvancedSecurityOverview,
  getHardwareMetrics,
  getLastScan,
  getNetworkOverview,
  getProtectionOverview,
  getRuntimeStatus,
  getScanHistory,
  getScanReport,
  inspectFileStatic,
  installAppUpdate,
  listScanDrives,
  ollamaDiscover,
  ollamaWarmModel,
  pickScanTargets,
  previewCleanupWithOptions,
  rollbackFirewallRules,
  runAllUpdates,
  startQuickScan,
  startScan,
  startScanJob,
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

  it('invokes typed Ollama AI, Advanced Security, and Sprint 11 maintenance commands', async () => {
    invokeMock.mockResolvedValue({} as never);
    const onAiEvent = vi.fn();

    await ollamaDiscover(false);
    await assistantChat({ message: 'Quick scan', allowCloud: false }, onAiEvent);
    await assistantExecuteAction(
      {
        action: {
          kind: 'startQuickScan',
          requiresConfirmation: true,
          blockedInCloudMode: true,
          targetPaths: [],
          cleanupOptions: { includeRecycleBin: false, includeBrowserCache: false },
          cleanupCandidateIds: [],
          summary: 'Start quick scan',
        },
        userConfirmed: true,
      },
      false,
    );
    await getAdvancedSecurityOverview();
    await inspectFileStatic('C:\\Windows\\System32\\notepad.exe');
    await previewCleanupWithOptions({ includeRecycleBin: true, includeBrowserCache: true });
    await emptyRecycleBin(true);
    await getHardwareMetrics();
    await ollamaWarmModel('gemma4:e2b');

    expect(invokeMock).toHaveBeenCalledWith('ollama_discover', { cloudEnabled: false });
    expect(invokeMock).toHaveBeenCalledWith('ollama_warm_model', { model: 'gemma4:e2b' });
    expect(invokeMock).toHaveBeenCalledWith(
      'assistant_chat',
      expect.objectContaining({
        request: { message: 'Quick scan', allowCloud: false },
        onEvent: expect.any(Object),
      }),
    );
    expect(invokeMock).toHaveBeenCalledWith('get_advanced_security_overview');
    expect(invokeMock).toHaveBeenCalledWith('inspect_file_static', {
      path: 'C:\\Windows\\System32\\notepad.exe',
    });
    expect(invokeMock).toHaveBeenCalledWith('preview_cleanup_with_options', {
      options: { includeRecycleBin: true, includeBrowserCache: true },
    });
    expect(invokeMock).toHaveBeenCalledWith('empty_recycle_bin', { confirmed: true });
    expect(invokeMock).toHaveBeenCalledWith('get_hardware_metrics');
  });

  it('invokes Sprint 13 concurrent multi-scan, drive enumeration, native picker, and 5-channel update commands', async () => {
    invokeMock.mockResolvedValue({} as never);
    const onProgress = vi.fn();

    await getActiveScans();
    await listScanDrives();
    await pickScanTargets('folder');
    await startScanJob({ mode: 'full', targets: ['D:\\'], useSmartCache: false }, onProgress);
    await checkUpdates();
    await runAllUpdates();
    await installAppUpdate('0.1.0-alpha.3', true);

    expect(invokeMock).toHaveBeenCalledWith('get_active_scans');
    expect(invokeMock).toHaveBeenCalledWith('list_scan_drives');
    expect(invokeMock).toHaveBeenCalledWith('pick_scan_targets', { targetKind: 'folder' });
    expect(invokeMock).toHaveBeenCalledWith(
      'start_scan_job',
      expect.objectContaining({
        request: { mode: 'full', targets: ['D:\\'], useSmartCache: false },
        onProgress: expect.any(Object),
      }),
    );
    expect(invokeMock).toHaveBeenCalledWith('check_updates');
    expect(invokeMock).toHaveBeenCalledWith('run_all_updates');
    expect(invokeMock).toHaveBeenCalledWith('install_app_update', {
      version: '0.1.0-alpha.3',
      confirmed: true,
    });
  });

  it('invokes Sprint 14 firewall protocol/port/UAC commands and read-only firewall/update AI actions', async () => {
    invokeMock.mockResolvedValue([] as never);

    await getNetworkOverview();
    await applyFirewallRule({
      id: null,
      name: 'Block Telemetry',
      applicationPath: '*',
      direction: 'outbound',
      action: 'block',
      profile: 'all',
      protocol: 'TCP',
      port: '443',
      enabled: true,
      expectedRevision: null,
    });
    await deleteFirewallRule('fw-1', 1);
    await rollbackFirewallRules();
    await assistantExecuteAction(
      {
        action: {
          kind: 'getNetworkOverview',
          requiresConfirmation: false,
          blockedInCloudMode: false,
          targetPaths: [],
          cleanupOptions: { includeBrowserCache: false, includeRecycleBin: false },
          cleanupCandidateIds: [],
          summary: 'Check firewall status',
        },
        userConfirmed: false,
      },
      false,
    );

    expect(invokeMock).toHaveBeenCalledWith('get_network_overview');
    expect(invokeMock).toHaveBeenCalledWith(
      'apply_firewall_rule',
      expect.objectContaining({
        draft: expect.objectContaining({
          name: 'Block Telemetry',
          applicationPath: '*',
          protocol: 'TCP',
          port: '443',
        }),
      }),
    );
    expect(invokeMock).toHaveBeenCalledWith('delete_firewall_rule', { id: 'fw-1', expectedRevision: 1 });
    expect(invokeMock).toHaveBeenCalledWith('rollback_firewall_rules');
    expect(invokeMock).toHaveBeenCalledWith(
      'assistant_execute_action',
      expect.objectContaining({
        cloudActive: false,
        request: expect.objectContaining({
          action: expect.objectContaining({ kind: 'getNetworkOverview' }),
        }),
      }),
    );
  });

  it('invokes Sprint 15 enable_firewall_profile command cleanly', async () => {
    invokeMock.mockResolvedValue({} as never);
    await enableFirewallProfile('private');
    expect(invokeMock).toHaveBeenCalledWith('enable_firewall_profile', { profile: 'private' });
  });
});
