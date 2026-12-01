import { mkdir, writeFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';

const output = resolve('design/clean-crayon-v2.figcraft-run.json');

const screens = [
  ['01 · Dashboard', 'Protection status banner, Quick/Full/Custom scan tiles, and 4 status summary rows.', 'Healthy / Connected / Off / Not connected'],
  ['02 · Protection', 'User-mode folder monitoring, USB drive policy, ransomware burst alerts, schedules, Integrity Baselines, Canary Decoys & Static PE Inspector.', 'User-mode watch + Integrity + Canary'],
  ['03 · Scan', 'Run scan, Quarantine, Exclusions, and signed Definition Updates with Pause/Resume/Cancel.', 'Dual-engine pipeline + Safe quarantine'],
  ['04 · Firewall', 'Windows Firewall profiles, ShieldPlus-scoped application rules, active connections, DNS & Web Guard.', 'INetFwPolicy2 + IP Helper + WebExtension'],
  ['05 · Privacy', 'Camera & Mic telemetry, CVE software version audit, Windows mitigations, and Web filtering.', 'CapabilityAccess + Uninstall + Advisories'],
  ['06 · Utilities', 'Temp/Cache cleanup & Recycle Bin preview, Storage w/ hidden counts, Startup impact, Shredder, WUA, Drivers & DXGI Hardware/Software Telemetry.', 'Allowlisted cleanup + DXGI/Win32 metrics'],
  ['07 · Activity', 'Category-filtered activity log, Scan report drill-down, redacted JSON export, and Notifications.', 'Correlated SQLite audit events'],
  ['08 · Settings', 'System/Light/Dark theme, English/Bahasa Indonesia, Tray preferences, Diagnostics & Local Ollama AI Runtime Setup.', 'Unprivileged IPC + Loopback Ollama AI'],
  ['09 · AI Assistant Dock', 'Global Clean Crayon bottom-right launcher, bilingual EN/ID streaming drawer, offline deterministic fallback & confirmation cards.', 'Local-first Intent Router + Cloud guard'],
];

const textNode = (value, fontSize, fontWeight, fill, width) => ({
  type: 'text',
  text: value,
  width,
  props: { fontFamily: 'Segoe UI', fontSize, fontWeight, fill },
  select: false,
});

const commands = [
  { command: 'file.new', params: { name: 'ShieldPlus · Clean Crayon v2' } },
  {
    command: 'design.configure',
    params: {
      preset: 'accessibility',
      grid: 4,
      radii: [8, 10, 12, 16],
      brand: ['#2359B0', '#17663C', '#87530C', '#A62632'],
    },
  },
];

screens.forEach(([title, summary, badge], index) => {
  const x = (index % 4) * 1320;
  const y = Math.floor(index / 4) * 840;
  const bannerBg = index === 0 ? '#EDF2E8' : '#F2F0E9';

  commands.push({
    command: 'node.create',
    params: {
      type: 'frame',
      x,
      y,
      width: 1180,
      height: 760,
      name: title,
      select: false,
      props: { fill: '#F7F5EF', stroke: '#D9DDE1', strokeWeight: 1, cornerRadius: 14, clip: true },
      children: [
        {
          type: 'frame',
          x: 0,
          y: 0,
          width: 204,
          height: 760,
          name: 'Sidebar',
          select: false,
          props: { fill: '#F2F0E9', stroke: '#E6E3DA', strokeWeight: 1, layout: 'vertical', gap: 10, padding: 16 },
          children: [
            textNode('ShieldPlus', 16, 650, '#202B35', 170),
            textNode(
              'Dashboard\nProtection\nScan\nFirewall\nPrivacy\nUtilities\nActivity\nSettings',
              13,
              500,
              '#202B35',
              170,
            ),
          ],
        },
        {
          type: 'frame',
          x: 204,
          y: 0,
          width: 976,
          height: 760,
          name: 'MainCanvas',
          select: false,
          props: { fill: '#FFFFFF', layout: 'vertical', gap: 18, padding: 26 },
          children: [
            textNode(title.replace(/^\d+ · /, ''), 24, 650, '#202B35', 860),
            {
              type: 'frame',
              width: 900,
              height: 120,
              name: 'HeroBanner',
              select: false,
              props: { fill: bannerBg, stroke: '#E6E3DA', strokeWeight: 1, cornerRadius: 12, layout: 'vertical', gap: 8, padding: 20 },
              children: [
                textNode(badge, 13, 600, '#17663C', 840),
                textNode(summary, 14, 400, '#52606C', 840),
              ],
            },
            {
              type: 'frame',
              width: 900,
              height: 92,
              name: 'ActionRow',
              select: false,
              props: { layout: 'horizontal', gap: 12, padding: 0 },
              children: ['Quick scan', 'Full scan', 'Custom scan'].map((label) => ({
                type: 'frame',
                width: 292,
                height: 82,
                name: label,
                select: false,
                props: { fill: '#FFFFFF', stroke: '#D9DDE1', strokeWeight: 1, cornerRadius: 10, layout: 'vertical', gap: 6, padding: 16 },
                children: [textNode(label, 14, 600, '#202B35', 250)],
              })),
            },
          ],
        },
      ],
    },
  });
});

commands.push({
  command: 'design.audit',
  params: { scope: 'document', preset: 'accessibility', minSeverity: 'low' },
});

await mkdir(dirname(output), { recursive: true });
await writeFile(output, JSON.stringify(commands, null, 2) + '\n', 'utf8');
console.log(`Generated ${output}`);
