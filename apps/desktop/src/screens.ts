export type ScreenId =
  | 'welcome' | 'dashboard' | 'protection' | 'quick-scan' | 'full-scan' | 'custom-scan'
  | 'removable-devices' | 'scan-progress' | 'scan-results' | 'real-time-protection'
  | 'quarantine' | 'exclusions' | 'firewall' | 'application-rules' | 'network-monitor'
  | 'web-protection' | 'behavioral-protection' | 'privacy' | 'vulnerabilities' | 'optimizer'
  | 'file-shredder' | 'startup-manager' | 'windows-update' | 'driver-update' | 'updates'
  | 'notifications' | 'activity' | 'settings' | 'system-tray';

export type Screen = {
  id: ScreenId;
  group: string;
  title: string;
  summary: string;
  state: string;
  detail: string;
};

export const screens: Screen[] = [
  { id: 'welcome', group: 'Getting started', title: 'Welcome and readiness', summary: 'Review what this foundation can and cannot do.', state: 'Prototype only', detail: 'No setup, permission request, or system change is performed.' },
  { id: 'dashboard', group: 'Overview', title: 'Security overview', summary: 'See verified capability state and the next safe step.', state: 'Unknown', detail: 'No production engine or Windows service is connected.' },
  { id: 'protection', group: 'Protection', title: 'Protection overview', summary: 'Review each capability together with its source and freshness.', state: 'Not implemented', detail: 'Microsoft Defender remains enabled and in control.' },
  { id: 'quick-scan', group: 'Scanning', title: 'Quick scan', summary: 'Scan high-risk Windows locations with the local ClamAV engine when available.', state: 'Conditional', detail: 'Requires the native desktop shell and a configured ClamAV engine.' },
  { id: 'full-scan', group: 'Scanning', title: 'Full system scan', summary: 'Review local volumes and exclusions before a full scan.', state: 'Not implemented', detail: 'No files or volumes are read.' },
  { id: 'custom-scan', group: 'Scanning', title: 'Custom scan', summary: 'Choose a path and review the exact scope before scanning.', state: 'Not implemented', detail: 'No path is opened or submitted.' },
  { id: 'removable-devices', group: 'Scanning', title: 'USB and external devices', summary: 'Review a removable device and choose a user-controlled action.', state: 'Unsupported', detail: 'No device monitoring or auto-scan is active.' },
  { id: 'scan-progress', group: 'Scanning', title: 'Scan progress', summary: 'Show measured work, skipped items, and cancellation state.', state: 'Conditional', detail: 'Shows progress only while the native Quick Scan command is processing files.' },
  { id: 'scan-results', group: 'Scanning', title: 'Scan results', summary: 'Show backend-reported engine coverage, errors, and findings.', state: 'Conditional', detail: 'Shows only a scan result returned by the local Rust backend.' },
  { id: 'real-time-protection', group: 'Protection', title: 'Real-time protection', summary: 'Distinguish user-mode observation from pre-access enforcement.', state: 'Unsupported', detail: 'No file monitoring is active; no on-access claim is made.' },
  { id: 'quarantine', group: 'Scanning', title: 'Quarantine', summary: 'Review evidence and authorization before restore or removal.', state: 'Empty', detail: 'No files are stored, held, or changed.' },
  { id: 'exclusions', group: 'Protection', title: 'File exclusions', summary: 'Review exact paths, scope, owner, and policy revision.', state: 'Not implemented', detail: 'No exclusions are active.' },
  { id: 'firewall', group: 'Network', title: 'Firewall', summary: 'Review policy without implying network enforcement.', state: 'Unsupported', detail: 'Windows Firewall and existing rules are unchanged.' },
  { id: 'application-rules', group: 'Network', title: 'Application rules', summary: 'Inspect process identity and a proposed connection action.', state: 'Unsupported', detail: 'No network rules are created.' },
  { id: 'network-monitor', group: 'Network', title: 'Network activity', summary: 'Show process identity, direction, destination, and data source.', state: 'Not implemented', detail: 'No connection data is collected.' },
  { id: 'web-protection', group: 'Network', title: 'Web protection', summary: 'Explain URL checks and browser integration status.', state: 'Not implemented', detail: 'No browsing data is inspected.' },
  { id: 'behavioral-protection', group: 'Protection', title: 'Ransomware and behavior', summary: 'Show evidence and confidence before a user-authorized response.', state: 'Not implemented', detail: 'No processes are monitored or stopped.' },
  { id: 'privacy', group: 'Privacy', title: 'Privacy protection', summary: 'Separate supported privacy signals from unavailable data.', state: 'Not implemented', detail: 'No device access is observed.' },
  { id: 'vulnerabilities', group: 'Privacy', title: 'Vulnerability assessment', summary: 'Show inventory source, update evidence, and data age.', state: 'Not implemented', detail: 'No inventory is read.' },
  { id: 'optimizer', group: 'Maintenance', title: 'System optimizer', summary: 'Preview allowlisted cleanup candidates before a reversible action.', state: 'Not implemented', detail: 'No files are modified.' },
  { id: 'file-shredder', group: 'Maintenance', title: 'File shredder', summary: 'Explain irreversibility and storage-media limits before deletion.', state: 'Not implemented', detail: 'No files are deleted.' },
  { id: 'startup-manager', group: 'Maintenance', title: 'Startup manager', summary: 'Review publisher and reversible startup changes.', state: 'Not implemented', detail: 'No startup entries are read or changed.' },
  { id: 'windows-update', group: 'Maintenance', title: 'Windows Update', summary: 'Review update source, applicability, consent, and reboot state.', state: 'Not implemented', detail: 'Windows Update is unchanged.' },
  { id: 'driver-update', group: 'Maintenance', title: 'Driver update', summary: 'Review publisher, signature, compatibility, and restart state.', state: 'Not implemented', detail: 'No drivers are changed.' },
  { id: 'updates', group: 'Maintenance', title: 'ShieldPlus updates', summary: 'Review signed application and definition generations.', state: 'Not implemented', detail: 'No updates are downloaded.' },
  { id: 'notifications', group: 'Activity', title: 'Notifications', summary: 'Review priority, source, timestamp, and recovery action.', state: 'Empty', detail: 'No notifications are stored.' },
  { id: 'activity', group: 'Activity', title: 'Activity history', summary: 'Review Quick Scan reports stored on this device.', state: 'Conditional', detail: 'Only local Quick Scan reports are currently recorded; service activity and other security events are unavailable.' },
  { id: 'settings', group: 'Settings', title: 'Settings', summary: 'Choose a local appearance preference.', state: 'Available', detail: 'Only the theme preference is saved by this shell.' },
  { id: 'system-tray', group: 'Settings', title: 'System tray', summary: 'Show truthful state and accessible actions outside the main window.', state: 'Not implemented', detail: 'The tray integration is unavailable.' },
];

export const screenById = new Map(screens.map((screen) => [screen.id, screen]));

export function routeFromHash(hash: string): ScreenId {
  const requested = hash.replace(/^#\/?/, '') as ScreenId;
  return screenById.has(requested) ? requested : 'dashboard';
}

