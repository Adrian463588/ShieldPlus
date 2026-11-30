# Information architecture

## Sitemap

```text
ShieldPlus
├─ Getting started
│  └─ Welcome and readiness
├─ Overview
│  └─ Security overview
├─ Protection
│  ├─ Protection overview / Antivirus
│  ├─ Real-time protection
│  ├─ USB and external devices
│  ├─ Web protection / anti-phishing
│  ├─ Ransomware and behavioral protection
│  ├─ Privacy protection
│  └─ Vulnerability assessment
├─ Scanning
│  ├─ Quick scan
│  ├─ Full system scan
│  ├─ Custom scan
│  ├─ Scan progress
│  ├─ Scan results
│  ├─ Quarantine
│  └─ File exclusions
├─ Network
│  ├─ Firewall
│  ├─ Application rules
│  └─ Network monitoring
├─ Maintenance
│  ├─ System optimizer
│  ├─ File shredder
│  ├─ Startup manager
│  ├─ Windows Update
│  ├─ Driver update
│  └─ ShieldPlus update manager
├─ Activity
│  ├─ Notifications
│  └─ Activity history
└─ Settings
   └─ System tray and security notifications
```

## Navigation model

Desktop uses a scrollable left navigation grouped by user task, a sticky breadcrumb/status bar, and one main content pane. At narrow widths, the rail becomes a labelled native select so the page does not force horizontal scrolling. Settings and nested tasks remain reachable from every screen.

## User journeys

- First run: welcome/readiness → dashboard → inspect capability source and Defender coexistence → choose a design preview or leave the app.
- On-demand scan: choose quick/full/custom → inspect scope and coverage → request permission in a future real implementation → show measured progress or Unknown/error → review report → optionally quarantine with confirmation.
- Degraded/offline: show which source is stale/unavailable → explain impact → offer safe recovery such as retry or open Windows Security → keep previous verified definitions if a future update fails.
- Quarantine: review detection evidence and hash → preview restore/delete → confirm action → authorize service → record result and recovery path.
- Settings: choose system/light/dark → save locally → report save error without claiming persistence if storage fails.

Detailed Mermaid flows are in [USER_FLOW](USER_FLOW.md). Every planned screen maps to a frame and route in [SCREEN_INVENTORY](SCREEN_INVENTORY.md).

