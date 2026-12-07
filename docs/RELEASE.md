# Build, update and release

## Alpha.8 candidate

The checkout builds `0.1.0-alpha.8`. The current public alpha is `0.1.0-alpha.7`. See [Revision 21 acceptance](../revisions/Revision_21/ACCEPTANCE.md) for upgrade evidence and publication status.

Before updating or removing ShieldPlus, let current scans finish and exit the desktop app. Setup checks whether the installed background service is still running. If it is, stop the local ShieldPlus service or restart Windows, then retry setup before opening ShieldPlus. Silent setup or removal returns exit code 3 when this check blocks the operation.

The installed and portable apps share the local service profile. When switching between versions, finish scans and stop the previous version's background service before starting the other package.

Run from the repository root on Windows x64 (`pwsh` or Windows PowerShell 5.1):

```powershell
npm --prefix apps/desktop ci
.\scripts\build-release.ps1
node .\scripts\generate-sbom.mjs target/release-evidence
```

This builds `shieldplus-service.exe`, `shieldplus-desktop.exe`, the NSIS per-user installer `target/release/bundle/nsis/ShieldPlus_<version>_x64-setup.exe`, and a self-contained portable folder/archive `target/release/bundle/portable/ShieldPlus_<version>_x64-portable.zip` containing both executables alongside `resources/` (`rules/`, `feeds/`), `extensions/shieldplus-browser/`, `LICENSE`, `README.md`, and `SHA256SUMS.txt`. `shieldplus-desktop.exe` automatically discovers `shieldplus-service.exe`, rules, feeds, and the browser extension in its own directory when launched from the portable folder.

Run the [release workflow](../.github/workflows/release.yml) on a candidate branch to build and exercise the NSIS lifecycle on a disposable Windows runner. It tests upgrade against the pinned alpha.7 release and checks retention of the existing database and Ollama model fixture. The workflow generates checksums, the resource manifest, SPDX SBOM and third-party notices. Tag-triggered publication requires the tag to match the built version and valid Authenticode signatures on the installer, desktop executable and service executable. Configure the approved signing identity before tagging. [Authenticode verification](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.security/get-authenticodesignature).

### Authenticode signing prerequisites (currently `BLOCKED` on `E14-F05` / `S13R-F10`)

The repository currently has **no** GitHub Actions signing secrets configured (`0` secrets) and **no** local code-signing certificates installed in `Cert:\CurrentUser\My` or `Cert:\LocalMachine\My`. Before tagging `v0.1.0-alpha.8` or any public signed release:

1. Provision an approved Windows code-signing / EV Authenticode certificate and RFC-3161 timestamp server URL outside source control (HSM token, Azure Trusted Signing, or protected CI signing step).
2. Wire a signing step into `.github/workflows/release.yml` **before** the existing `Get-AuthenticodeSignature` check so `shieldplus-service.exe`, `shieldplus-desktop.exe`, and `ShieldPlus_<version>_x64-setup.exe` (and portable binaries before zipping) carry valid, timestamped signatures.
3. Never disable or bypass the `Get-AuthenticodeSignature` verification gate in `.github/workflows/release.yml` just to push a tag.

## Sprint 0 development installer

From the repository root on Windows x64, run `npm --prefix apps/desktop ci` and `npm --prefix apps/desktop run tauri:foundation`. The NSIS installer is generated under `target/release/bundle/nsis/`. The foundation profile uses a separate application identifier and installs for the current user as **ShieldPlus Foundation**. It requires WebView2 to be installed before setup. Setup does not fetch WebView2, register a Windows service, or install a scanner. The installer is unsigned and for development testing.

Foundation CI installs and removes the shell silently on a disposable Windows runner. Windows 11 desktop acceptance also requires verifying launch, onboarding, DPI and keyboard behavior, and uninstall interactively. See the [Tauri Windows installer guide](https://v2.tauri.app/distribute/windows-installer/).

## Product release

Windows x64 MSVC Rust toolchain, Node/pnpm lockfile, WebView2 runtime, WDK only for driver spike. Pin verified tool versions after repo inspection. Build with Cargo and Tauri; NSIS EXE or MSI primary, second format after tests. Installer installs service with explicit elevation, sets ACLs, registers tray/context menu only if opted in; uninstaller removes own service/rules/tasks, offers retain/export/delete user data, never removes Defender settings. Use Authenticode for binaries/installer and Tauri updater signatures (distinct). Protect private keys outside source and ordinary CI; verify final bytes after signing. Driver requires Microsoft-supported signing and distribution; no test signing production. Cost of certificates/audit may be nonzero; free user access is still possible.

Update channels: FreshClam official cadence respecting retry/fair use; signed YARA bundle (compile/test in staging); optional vetted domain/hash feeds per terms; app/engine verified packages. Stage -> verify -> health test -> atomic activation -> audit; preserve previous verified generation, reject arbitrary downgrade, backoff with jitter, offline import verifies same trust. App/service schema upgrade coordinated with maintenance window and rollback compatibility; no auto elevated update from user-writable directory. Windows/driver updates via WUA, not custom unsigned packages. GitHub Actions build, test, SBOM SPDX/CycloneDX, dependency scan, provenance and release draft; publish only after approval. ShieldPlus project source is licensed GPL-3.0-or-later. This does not grant rights to third-party engines, signatures, or rules. Before distributing a combined package, review ClamAV GPLv2 obligations and exact terms of every component; a process boundary alone is not legal assurance. Track every component and feed version/license/source/redistribution permission. No paid infrastructure is required for normal operation; hosting quotas and signing remain constraints.
