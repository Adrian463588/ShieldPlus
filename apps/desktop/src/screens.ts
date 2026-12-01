export type NavId =
  | 'dashboard'
  | 'protection'
  | 'scan'
  | 'firewall'
  | 'privacy'
  | 'utilities'
  | 'activity'
  | 'settings';

export type NavItem = {
  id: NavId;
  label: string;
  labelId: string;
};

export const PRIMARY_NAV: NavItem[] = [
  { id: 'dashboard', label: 'Dashboard', labelId: 'Ringkasan' },
  { id: 'protection', label: 'Protection', labelId: 'Perlindungan' },
  { id: 'scan', label: 'Scan', labelId: 'Pemindaian' },
  { id: 'firewall', label: 'Firewall', labelId: 'Firewall' },
  { id: 'privacy', label: 'Privacy', labelId: 'Privasi' },
  { id: 'utilities', label: 'Utilities', labelId: 'Utilitas' },
  { id: 'activity', label: 'Activity', labelId: 'Aktivitas' },
  { id: 'settings', label: 'Settings', labelId: 'Pengaturan' },
];

export type ResolvedRoute = {
  nav: NavId;
  tab?: string;
};

const ROUTE_ALIASES: Record<string, ResolvedRoute> = {
  dashboard: { nav: 'dashboard' },
  protection: { nav: 'protection' },
  'real-time-protection': { nav: 'protection', tab: 'monitoring' },
  'removable-devices': { nav: 'protection', tab: 'usb' },
  'behavioral-protection': { nav: 'protection', tab: 'behavior' },
  scan: { nav: 'scan', tab: 'run' },
  'quick-scan': { nav: 'scan', tab: 'run' },
  'full-scan': { nav: 'scan', tab: 'run' },
  'custom-scan': { nav: 'scan', tab: 'run' },
  'scan-progress': { nav: 'scan', tab: 'run' },
  'scan-results': { nav: 'scan', tab: 'run' },
  quarantine: { nav: 'scan', tab: 'quarantine' },
  exclusions: { nav: 'scan', tab: 'exclusions' },
  updates: { nav: 'scan', tab: 'updates' },
  firewall: { nav: 'firewall', tab: 'rules' },
  'application-rules': { nav: 'firewall', tab: 'rules' },
  'network-monitor': { nav: 'firewall', tab: 'connections' },
  'web-protection': { nav: 'firewall', tab: 'web' },
  privacy: { nav: 'privacy', tab: 'media' },
  vulnerabilities: { nav: 'privacy', tab: 'vulnerabilities' },
  utilities: { nav: 'utilities', tab: 'cleanup' },
  optimizer: { nav: 'utilities', tab: 'cleanup' },
  'file-shredder': { nav: 'utilities', tab: 'shredder' },
  'startup-manager': { nav: 'utilities', tab: 'startup' },
  'windows-update': { nav: 'utilities', tab: 'updates' },
  'driver-update': { nav: 'utilities', tab: 'updates' },
  activity: { nav: 'activity', tab: 'events' },
  notifications: { nav: 'activity', tab: 'notifications' },
  settings: { nav: 'settings', tab: 'general' },
  'system-tray': { nav: 'settings', tab: 'general' },
};

export function resolveRouteFromHash(hash: string): ResolvedRoute {
  const clean = hash.replace(/^#\/?/, '').trim();
  const [segment, query] = clean.split('?');
  const base = ROUTE_ALIASES[segment] ?? { nav: 'dashboard' };
  if (!query) return base;
  const params = new URLSearchParams(query);
  const tab = params.get('tab') ?? base.tab;
  return tab ? { nav: base.nav, tab } : base;
}

export function routeToHash(nav: NavId, tab?: string): string {
  return tab ? `#/${nav}?tab=${encodeURIComponent(tab)}` : `#/${nav}`;
}
