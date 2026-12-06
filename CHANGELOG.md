# Changelog

Changes listed below describe the published foundation preview and the current development candidate. [Published releases](https://github.com/Adrian463588/ShieldPlus/releases).

## v0.1.0-alpha.8 — candidate

- Give each scan report separate ClamAV and YARA-X outcomes and retain the definition or rule generation recorded during the scan.
- Create a unique canary marker and report a Windows file change once per activation. Keep existing files and alert history.
- Refuse in-place setup or removal when the installed background service is still running. Keep the installation intact so setup can be retried after the service stops.
- Enforce optional manifest expiration (`expiresAtUnixSeconds`) on offline bundles, expose `canary` and `integrity` timeline filters in Activity, and cite scan/correlation IDs in local AI summaries.
- Keep explicit latest-scan requests on the scan report in English and Indonesian, including when the request mentions threats. Integrity summaries use baseline IDs and states.
- Exercise product install, upgrade, rollback, and uninstall on a disposable Windows runner (`Release` run `47609827173`). Check Authenticode before uploading release executables.

## v0.1.0-alpha.1 — source foundation preview

- Publish the existing Rust workspace and Tauri desktop development shell as a source-only preview.
- Document the implemented development slice and unavailable security capabilities.
- Add GitHub workflow guidance, contribution instructions, and release limitations.
- No installer, signed binary, production scanner acceptance, Windows Service, continuous monitoring, USB scanning, scheduler, or background protection is included.
