# Revision 13 — Security & Supply Chain Review

## 1. Privilege Separation & IPC Boundary
- **Unprivileged Desktop UI**: `apps/desktop/src-tauri` removed direct SQLite (`rusqlite`) and scanner crate dependencies. All domain mutations and OS inspections cross Win32 named pipes (`\\.\pipe\ShieldPlusService` in SCM mode or SID-scoped `\\.\pipe\ShieldPlusUser-<SID>` in local-session mode).
- **Caller Authorization (`crates/shieldplus-service/src/auth.rs`)**: Every request validates `IPC_PROTOCOL_VERSION`, peer PID/SID (`CallerIdentity`), and elevation status (`is_admin`). Sensitive actions (`ApplyFirewallRule`, `DeleteFirewallRule`, `RollbackFirewallRules`, `SetDnsProtection` with `apply_hosts_sinkhole: true`, system-wide maintenance) fail closed with `ApiErrorCode::Unauthorized` for non-administrator tokens — verified in `non_admin_authorization_blocks_privileged_actions_and_versions_match`.
- **Command & SQL Hygiene**: Shell commands never interpolate untrusted UI strings; parameterized SQLite queries live strictly behind `shieldplus-storage` with optimistic `expected_revision` checks on settings and exclusions.

## 2. Scanner, Quarantine & Cryptographic Bundle Controls
- **No Raw Malware / EICAR in Git**: `resources/rules/baseline.yar` uses structural rules + non-EICAR verification markers while leaving Microsoft Defender completely untouched (`Defender`, `HVCI`, `SecureBoot`, `UAC` remain enabled).
- **Cryptographic Verification (`bundles.rs`)**: Offline/update `.zip` bundles verify ECDSA P-256 signatures against the pinned verifying key, reject sequence-number downgrades, reject zip-slip traversal paths, and bound uncompressed sizes.
- **Quarantine Safety (`quarantine.rs`)**: Quarantined artifacts move into `SPVAULT1` XOR-masked non-executable containers backed by an atomic SQLite journal with pending-move crash recovery and explicit confirmation + collision checks (`FailIfExists` / `RenameWithSuffix`) on restore/delete.

## 3. Supply Chain, SBOM & Licenses
- Generated [sbom-spdx.json](evidence/sbom-spdx.json) (`SPDX-2.3`, `657` packages from `Cargo.lock` & `apps/desktop/package-lock.json` targeted at `x86_64-pc-windows-msvc`).
- Generated [LICENSE-THIRD-PARTY.md](evidence/LICENSE-THIRD-PARTY.md); Cargo workspace dependencies conform to `deny.toml` (`Apache-2.0`, `MIT`, `BSD-*`, `MPL-2.0`, `ISC`, `Zlib`, `Unicode-3.0`, `Apache-2.0 WITH LLVM-exception`). Dev-only npm package `caniuse-lite` carries `CC-BY-4.0`.
- Verified release SHA-256 hashes in [SHA256SUMS.txt](evidence/SHA256SUMS.txt).

## 4. Residual Risks & Explicit Security Blockers
1. **Unsigned Binaries**: Local host lacks EV/Authenticode signing certificates (`E03-F03`, `E09-F03` `BLOCKED` until release signing keys exist).
2. **User-Mode Monitoring Scope**: Continuous protection uses `ReadDirectoryChangesW`; pre-execution / native on-access blocking (`E06-F03`) remains `BLOCKED` until a WHQL-signed filesystem minifilter driver is built and audited.
3. **Browser & DNS Scope**: No TLS/HTTPS MITM proxy is installed. Phishing/tracker rules apply via the MV3 extension (`extensions/shieldplus-browser/`) or administrator-approved `hosts` entries; DoH/VPN bypass is disclosed truthfully in UI and docs.
4. **Pending CI & Lab Gates**: `cargo audit` and `cargo deny check` run in CI; elevated WFP/Firewall live mutation tests (`E05-F01`), VM clean-install tests, and independent AV lab verification (`E09-F04`) remain open before public production GA.
