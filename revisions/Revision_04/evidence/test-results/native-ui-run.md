# Native Windows Quick Scan observation

- Date: 2026-12-01 (Asia/Jakarta)
- Platform: Windows 11 Pro x64, build 26300.
- Application: native Tauri desktop debug build, launched with `SHIELDPLUS_CLAMAV_EXECUTABLE` and `SHIELDPLUS_CLAMAV_DATABASE` pointing to the locally installed ClamAV 1.5.3 and `D:\Antivirus\database`. The test process used a sandbox `USERPROFILE`, `TEMP`, `APPDATA`, and `PROGRAMDATA` below `revisions/Revision_04/evidence/fixtures/native-shell-sandbox-20261201`.
- Fixture scope: Downloads, Desktop, TEMP, current-user Startup, and ProgramData Startup. The CLI cross-check is preserved in `../raw-logs/final-clamav-native-targets.log`; it shows eight benign files returning `OK`, exit code 0, and ClamAV's stale-database warning.

## Observed application behavior

1. Dashboard showed actual runtime state: ClamAV stale, YARA-X unavailable, Windows Service not implemented, and overall protection Unknown.
2. Quick Scan started through the Tauri command and progress channel. The native result view showed 8 scanned, 0 detected, 0 skipped, 0 errors.
3. The terminal status was Partial and the verdict was Unknown. The database signature version was 28096, built 2026-08-18 and older than seven days. A test-only YARA-X rule was not loaded in the app.
4. This result applies only to the benign sandbox files and the configured ClamAV run. It does not prove complete system coverage, current malware protection, release engine packaging, or persistence.

## Evidence limit

The live Dashboard, Quick Scan, progress, and result views were visually inspected, but a native application screenshot was not saved. `evidence/screenshots/figcraft/quick-scan-runtime-states.png` is a FigCraft design artifact and is not evidence of the running application. Native UI automation was unavailable because `tauri-driver` and Edge WebDriver were not installed. End-to-end cancellation was not rerun after the latest scanner edits.
