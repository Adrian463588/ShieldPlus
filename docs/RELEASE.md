# Build, update and release

## Alpha.8 candidate

The checkout builds `0.1.0-alpha.8`. The current public alpha is `0.1.0-alpha.7`. The candidate still needs Authenticode signing, live upgrade verification with the previous sidecar running, and release approval. [Revision 20 acceptance](../revisions/Revision_20/ACCEPTANCE.md).

Run from the repository root on Windows x64 (`pwsh` or Windows PowerShell 5.1):

```powershell
npm --prefix apps/desktop ci
.\scripts\build-release.ps1
node .\scripts\generate-sbom.mjs target/release-evidence
```

This builds `shieldplus-service.exe`, `shieldplus-desktop.exe`, the NSIS per-user installer `target/release/bundle/nsis/ShieldPlus_<version>_x64-setup.exe`, and a self-contained portable folder/archive `target/release/bundle/portable/ShieldPlus_<version>_x64-portable.zip` containing both executables alongside `resources/` (`rules/`, `feeds/`), `extensions/shieldplus-browser/`, `LICENSE`, `README.md`, and `SHA256SUMS.txt`. `shieldplus-desktop.exe` automatically discovers `shieldplus-service.exe`, rules, feeds, and the browser extension in its own directory when launched from the portable folder.

Pushing a `v*` Git tag triggers [the release workflow](../.github/workflows/release.yml) to build, test, generate `SHA256SUMS.txt`, `BUNDLED-RESOURCES.sha256`, `sbom-spdx.json`, and `LICENSE-THIRD-PARTY.md`, and publish pre-release assets. Builds remain unsigned alpha packages until EV Authenticode signing completes.

## Sprint 0 development installer

From the repository root on Windows x64, run `npm --prefix apps/desktop ci` and `npm --prefix apps/desktop run tauri:foundation`. The NSIS installer is generated under `target/release/bundle/nsis/`. The foundation profile uses a separate application identifier and installs for the current user as **ShieldPlus Foundation**. It requires WebView2 to be installed before setup. Setup does not fetch WebView2, register a Windows service, or install a scanner. The installer is unsigned and for development testing.

Foundation CI installs and removes the shell silently on a disposable Windows runner. Windows 11 desktop acceptance also requires verifying launch, onboarding, DPI and keyboard behavior, and uninstall interactively. See the [Tauri Windows installer guide](https://v2.tauri.app/distribute/windows-installer/).

## Product release

Windows x64 MSVC Rust toolchain, Node/pnpm lockfile, WebView2 runtime, WDK only for driver spike. Pin verified tool versions after repo inspection. Build with Cargo and Tauri; NSIS EXE or MSI primary, second format after tests. Installer installs service with explicit elevation, sets ACLs, registers tray/context menu only if opted in; uninstaller removes own service/rules/tasks, offers retain/export/delete user data, never removes Defender settings. Use Authenticode for binaries/installer and Tauri updater signatures (distinct). Protect private keys outside source and ordinary CI; verify final bytes after signing. Driver requires Microsoft-supported signing and distribution; no test signing production. Cost of certificates/audit may be nonzero; free user access is still possible.

Update channels: FreshClam official cadence respecting retry/fair use; signed YARA bundle (compile/test in staging); optional vetted domain/hash feeds per terms; app/engine verified packages. Stage -> verify -> health test -> atomic activation -> audit; preserve previous verified generation, reject arbitrary downgrade, backoff with jitter, offline import verifies same trust. App/service schema upgrade coordinated with maintenance window and rollback compatibility; no auto elevated update from user-writable directory. Windows/driver updates via WUA, not custom unsigned packages. GitHub Actions build, test, SBOM SPDX/CycloneDX, dependency scan, provenance and release draft; publish only after approval. ShieldPlus project source is licensed GPL-3.0-or-later. This does not grant rights to third-party engines, signatures, or rules. Before distributing a combined package, review ClamAV GPLv2 obligations and exact terms of every component; a process boundary alone is not legal assurance. Track every component and feed version/license/source/redistribution permission. No paid infrastructure is required for normal operation; hosting quotas and signing remain constraints.
