# Revision 15 — Security Review

## Controls Verified & Maintained
1. **Transport & Redirect Security (`crates/shieldplus-windows/src/http.rs`)**:
   - Online release checks use OS `WinHTTP` with `WINHTTP_FLAG_SECURE` (`SChannel` OS certificate store — certificate validation is never relaxed).
   - Host allowlist restricts all HTTP fetches and redirects (`WINHTTP_DISABLE_REDIRECTS` + per-hop re-validation up to 5 hops) strictly to `api.github.com`, `github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com`, and `codeload.github.com`.
2. **Installer Integrity & Session Boundary (`updater.rs`, `auth.rs`, `backend.rs`)**:
   - `InstallAppUpdate { confirmed: false, .. }` is rejected in `auth.rs` with `ApiErrorCode::InvalidInput`.
   - `stage_verified_app_installer` requires both an allowlisted HTTPS asset URL and a matching 64-hex SHA-256 entry from `SHA256SUMS.txt`, deleting the staged `.exe` on mismatch.
   - `backend.rs` checks `is_safe_staged_installer_path` (absolute, no `..`, `.exe`, under `\ShieldPlus\downloads\`) and `!is_reparse_point(path)` before spawning interactively outside Session 0.
3. **Host Defenses & Scan Integrity**:
   - Defender, UAC, Secure Boot, HVCI, and Windows Firewall remain untouched.
   - Reparse points continue to be skipped cleanly in scan traversal and native file launch guards.
   - `CleanupFileIdentity` handle/size/mtime re-verification + TOCTOU deletion guards and `CleanupGate` remain intact.

## Residual Risks
- Binaries in `v0.1.0-alpha.3` remain unsigned pending EV Authenticode code signing (`E14-F05`).
- User-space folder monitoring (`ReadDirectoryChangesW`) detects post-write file changes; pre-execution kernel blocking awaits a signed minifilter (`E06-F03`).
- Elevated Windows Firewall, system `hosts`, and SCM service install flows still require administrator elevation and separate clean-VM verification.
