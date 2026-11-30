import { mkdir, writeFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';

const output = resolve('revisions/Revision_03/wireframes/sprint-0.figcraft-run.json');
const screens = [
  ['welcome', 'Welcome and readiness', 'Confirm local-only boundaries before setup begins.', 'No setup or permission change is performed in this prototype.'],
  ['dashboard', 'Security overview', 'See what ShieldPlus can currently verify and what remains unavailable.', 'Protection state: Unknown. No engine or service is connected.'],
  ['protection', 'Protection overview', 'Review capability, source, freshness, and current limitations.', 'Not implemented. Microsoft Defender remains in control.'],
  ['quick-scan', 'Quick scan', 'Choose a documented scope before starting an on-demand scan.', 'Not implemented. No files are inspected.'],
  ['full-scan', 'Full system scan', 'Review local volume coverage and exclusions before scanning.', 'Not implemented. No files are inspected.'],
  ['custom-scan', 'Custom scan', 'Select a path and review the exact scope before scanning.', 'Not implemented. No path is read.'],
  ['removable-devices', 'USB and external devices', 'Review a mounted device before choosing a scan action.', 'Unsupported in Sprint 0. No device is monitored.'],
  ['scan-progress', 'Scan progress', 'Show measured work, skipped items, and cancellation state.', 'Illustrative state only. No scan is running.'],
  ['scan-results', 'Scan results', 'Show engine coverage, errors, and findings with evidence.', 'Illustrative state only. No file was scanned.'],
  ['real-time-protection', 'Real-time protection', 'Distinguish user-mode file observation from pre-access enforcement.', 'Unsupported in Sprint 0. No monitoring is active.'],
  ['quarantine', 'Quarantine review', 'Review evidence and authorization before restore or removal.', 'Empty state. No files are held or changed.'],
  ['exclusions', 'File exclusions', 'Review exact paths, scope, owner, and policy revision.', 'Not implemented. No exclusions are active.'],
  ['firewall', 'Firewall', 'Review application policy without implying network enforcement.', 'Unsupported in Sprint 0. Windows Firewall is unchanged.'],
  ['application-rules', 'Application rules', 'Inspect the owning process and proposed connection action.', 'Unsupported in Sprint 0. No rules are created.'],
  ['network-monitor', 'Network activity', 'Show process identity, direction, destination, and data source.', 'Not implemented. No connections are collected.'],
  ['web-protection', 'Web protection', 'Explain supported URL checks and browser integration status.', 'Not implemented. No browsing data is inspected.'],
  ['behavioral-protection', 'Ransomware and behavior', 'Show evidence and confidence before a user-authorized response.', 'Not implemented. No processes are monitored.'],
  ['privacy', 'Privacy protection', 'Separate supported device privacy signals from unavailable data.', 'Not implemented. No device access is observed.'],
  ['vulnerabilities', 'Vulnerability assessment', 'Show inventory source, update evidence, and data age.', 'Not implemented. No inventory is read.'],
  ['optimizer', 'System optimizer', 'Preview allowlisted cleanup candidates before a reversible action.', 'Not implemented. No files are modified.'],
  ['file-shredder', 'File shredder', 'Explain irreversibility and storage-media limits before deletion.', 'Not implemented. No files are deleted.'],
  ['startup-manager', 'Startup manager', 'Review publisher and reversible startup changes.', 'Not implemented. No startup entries are read or changed.'],
  ['windows-update', 'Windows Update', 'Review update source, applicability, consent, and reboot status.', 'Not implemented. Windows Update is unchanged.'],
  ['driver-update', 'Driver update', 'Review publisher, signature, compatibility, and restart state.', 'Not implemented. No drivers are changed.'],
  ['updates', 'ShieldPlus updates', 'Review signed application and definition generations.', 'Not implemented. No updates are downloaded.'],
  ['notifications', 'Notifications', 'Review priority, source, timestamp, and recovery action.', 'Empty state. No notifications are stored.'],
  ['activity', 'Activity history', 'Review locally recorded actions with redacted export controls.', 'Empty state. No security activity is recorded.'],
  ['settings', 'Settings', 'Choose a local appearance preference and see its saved state.', 'Theme preference is local to this prototype only.'],
  ['system-tray', 'System tray', 'Show truthful state and accessible actions outside the main window.', 'Not implemented. No background service is running.'],
];

const text = (value, fontSize, fontWeight, fill, width) => ({
  type: 'text', text: value, width, props: { fontFamily: 'Segoe UI', fontSize, fontWeight, fill }, select: false,
});
const tile = (title, body) => ({
  type: 'frame', width: 290, height: 116, name: title,
  props: { fill: '#FFFFFF', stroke: '#D9DDE1', strokeWeight: 1, cornerRadius: 14, layout: 'vertical', gap: 10, padding: 16 },
  children: [text(title, 16, 600, '#202B35'), text(body, 13, 400, '#52606C', 250)], select: false,
});

const commands = [
  { command: 'file.new', params: { name: 'ShieldPlus · Sprint 0 wireframes' } },
  { command: 'design.configure', params: { preset: 'accessibility', grid: 4, radii: [8, 12, 16], brand: ['#2359B0', '#17663C', '#87530C'] } },
];

screens.forEach(([id, title, subtitle, state], index) => {
  const x = (index % 4) * 1400;
  const y = Math.floor(index / 4) * 900;
  const details = id === 'dashboard'
    ? [tile('Coverage', 'Unknown · no scanner connected'), tile('Windows Security', 'Defender remains enabled'), tile('Next step', 'Sprint 1 service and scan spike')]
    : id === 'settings'
      ? [tile('Appearance', 'System · Light · Dark'), tile('Privacy', 'Local preference only'), tile('Accessibility', 'Keyboard and reduced motion')]
      : [tile('Primary state', state), tile('User action', 'Review scope and limitations'), tile('Recovery', 'No system change was made')];
  const root = {
    command: 'node.create',
    params: {
      type: 'frame', x, y, width: 1280, height: 800, name: `${String(index + 1).padStart(2, '0')} · ${title}`, select: false,
      props: { fill: '#F7F5EF', cornerRadius: 16, clip: true },
      children: [
        {
          type: 'frame', x: 0, y: 0, width: 208, height: 800, name: 'Navigation', select: false,
          props: { fill: '#FFFFFF', stroke: '#D9DDE1', strokeWeight: 1, layout: 'vertical', gap: 16, padding: 24 },
          children: [
            text('ShieldPlus', 22, 650, '#202B35'),
            text('LOCAL-FIRST · WINDOWS', 11, 600, '#52606C'),
            text('Overview\nProtection\nScan and quarantine\nNetwork\nPrivacy\nMaintenance\nActivity\nSettings', 13, 500, '#202B35', 160),
            text('Prototype only', 12, 600, '#87530C'),
          ],
        },
        {
          type: 'frame', x: 248, y: 42, width: 984, height: 710, name: 'Page content', select: false,
          props: { layout: 'vertical', gap: 18, padding: 0 },
          children: [
            text(title, 30, 650, '#202B35'),
            text(subtitle, 15, 400, '#52606C', 900),
            {
              type: 'frame', width: 944, height: 164, name: 'Truthful status panel', select: false,
              props: { fill: '#FFFFFF', stroke: '#D9DDE1', strokeWeight: 1, cornerRadius: 16, layout: 'vertical', gap: 10, padding: 22 },
              children: [
                text(id === 'dashboard' ? 'PROTECTION · UNKNOWN' : 'SPRINT 0 · DESIGN PREVIEW', 12, 650, '#87530C'),
                text(id === 'dashboard' ? 'No security engine connected' : title, 23, 650, '#202B35'),
                text(state, 14, 400, '#52606C', 860),
              ],
            },
            {
              type: 'frame', width: 944, height: 126, name: 'Auto-layout information tiles', select: false,
              props: { layout: 'horizontal', gap: 16, padding: 0 },
              children: details,
            },
            text('No scan, protection, cleanup, network policy, or device change is performed by this design.', 13, 500, '#52606C', 920),
          ],
        },
      ],
    },
  };
  commands.push(root);
});

commands.push({ command: 'design.audit', params: { scope: 'document', preset: 'accessibility', minSeverity: 'low' } });
await mkdir(dirname(output), { recursive: true });
await writeFile(output, JSON.stringify(commands, null, 2) + '\n', 'utf8');
console.log(`Wrote ${commands.length} FigCraft commands for ${screens.length} screens to ${output}`);
