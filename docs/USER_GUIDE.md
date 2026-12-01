# ShieldPlus User Guide

ShieldPlus is a local-first Windows 11 security suite designed to run offline or with minimal local signature updates without mandatory accounts or VPN interception. Microsoft Defender remains active alongside ShieldPlus unless you separately configure Windows security settings.

## Sections

- **Dashboard**: Shows your current protection summary, Quick/Full/Custom scan shortcuts, and quick links to background protection, USB checks, Firewall, and definition updates. When the background service is not running, click **Start protection service** to run protection in your current Windows session.
- **Protection**:
  - **Real-time & Performance**: Turns user-space folder watching (`Downloads`, `Desktop`) on or off and selects Power/Gaming throttling (`Balanced`, `Performance`, `Battery saver`, `Gaming`). Note: User-space watching alerts on file writes rather than blocking programs before execution.
  - **USB & External Drives**: Choose *Ask before scanning*, *Scan automatically*, or *Do not prompt* when removable drives attach.
  - **Ransomware & Behavior**: Monitors rapid multi-file change bursts in watched folders and lets you review or quarantine flagged files.
  - **Schedules**: Configure daily, weekly, or interval background scans.
  - **Integrity & Inspector**: Record SHA-256 + Authenticode baselines of critical programs, configure alert-only synthetic canary folders, inspect binary PE headers and digital signatures safely without executing files, and review correlated detections.
- **Scan**:
  - **Run scan**: Run Quick, Full, Custom, or Smart (cache-accelerated) scans with Pause, Resume, Cancel, Quarantine actions, and redacted JSON report export.
  - **Quarantine**: Isolated files are kept non-executable inside ShieldPlus's vault. Restore creates a safe copy if the original filename already exists; Delete requires explicit confirmation.
  - **Exclusions**: Exclude verified file paths, folders, or SHA-256 hashes with an audit reason.
  - **Definition updates**: Update ClamAV definitions via FreshClam, import signed offline `.zip` bundles, or roll back to the prior verified version.
- **Firewall**: View Windows Firewall profile status, manage application rules created cleanly under ShieldPlus (`Reset ShieldPlus rules` never alters default OS or third-party firewall rules), inspect active TCP/UDP endpoints, configure local DNS domain filtering, and load the Manifest V3 browser extension (`extensions/shieldplus-browser`) without HTTPS decryption.
- **Privacy**: Audit Windows Camera and Microphone app access, check installed desktop apps against the local CVE advisory feed, verify Windows protections (Defender, DEP, ASLR, CFG, Memory Integrity, UAC, BitLocker), and manage local web filtering categories.
- **Utilities**: Preview temporary folder cleanup (with opt-in Edge/Chrome HTTP `Cache_Data` and separate confirmed Empty Recycle Bin), analyze folder sizes with hidden-item counts, monitor live CPU/RAM/GPU/Disk telemetry and publisher-enriched software inventory, toggle startup apps with impact hints, inspect storage hardware before shredding files, query Windows Update, and list device drivers.
- **Activity & Settings**: Filter security activity events, browse saved scan reports, review notifications, export redacted logs, switch Light/Dark/System themes or English/Bahasa Indonesia, configure minimize-to-tray, configure local Ollama models (with optional model downloads and opt-in Cloud chat guidance), and view redacted diagnostics.
- **Assistant**: Open the bottom-right **Assistant** button to ask questions or request safe ShieldPlus actions in English or Bahasa Indonesia. Every system scan, update, cleanup execution, or Recycle Bin wipe requires explicit confirmation, and Cloud mode remains chat-only.
