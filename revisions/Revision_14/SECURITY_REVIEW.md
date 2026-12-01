# Revision 14 — Security & Supply Chain Review (`E14-F03`)

## 1. AI & Ollama Isolation Boundaries
- **Loopback SSRF Lock (`ollama.rs`)**: `resolve_loopback_endpoint()` restricts Ollama HTTP strictly to `http://127.0.0.1`, `localhost`, or `[::1]` without embedded credentials. `reqwest` uses `.no_proxy()`, `redirect::Policy::none()`, connect timeout `2s`, bounded `1 MiB` NDJSON buffer, `num_ctx` clamped `2048..=4096`, and max 1 concurrent generation (`ai_active`).
- **CSP Preserved (`tauri.conf.json`)**: WebView `connect-src` stays strict (`'self' ipc: http://ipc.localhost`); JavaScript UI never calls Ollama directly.
- **Prompt Injection & Confirmation Firewall (`assistant.rs`, `auth.rs`)**:
  - `AssistantChatRequest` and `AssistantIntentProposal` enforce `#[serde(deny_unknown_fields)]`.
  - `check_prompt_policy()` rejects OS script injection (`powershell`, `cmd.exe`, `reg delete`, `drop table`, `disable defender`, `bypass confirmation`, credential theft).
  - Model tool calls cannot unset confirmation flags: `requires_confirmation` and `blocked_in_cloud_mode` are overwritten authoritatively by Rust (`AssistantActionKind`), and Cloud mode refuses host mutations.
  - `auth.rs` enforces explicit `confirmed: true` for `EmptyRecycleBin`, `DeleteQuarantine`, and `ExecuteShred`.

## 2. Host Integrity, Static PE Inspection & Canary Safety (`E12`)
- **Non-Executing PE Parser (`inspect.rs`)**: Reads at most `256 KiB` with checked bounds (`get()`/`checked_add()`), handles truncated headers without panic (`windows_adapters.rs`), and verifies Authenticode/Catalog certificates read-only offline (`WTD_REVOCATION_CHECK_NONE`).
- **Safe Decoys (`security_ops.rs`)**: Canary markers contain synthetic plain text with zero credentials and zero process killing/freezing; disarms cleanly removing only tracked marker files.
- **Privacy in Cleanup (`utilities_ops.rs`)**: Opt-in browser cache targets `Cache_Data` directories only, never reading or modifying passwords, cookies, bookmarks, history, or tokens.

## 3. Supply Chain & License Audit
- Generated `SPDX-2.3` SBOM ([sbom-spdx.json](evidence/sbom-spdx.json), `672` packages) and [LICENSE-THIRD-PARTY.md](evidence/LICENSE-THIRD-PARTY.md).
- Added only already-locked `reqwest = "=0.13.5"` (`default-features = false`, `features = ["json"]`) in `apps/desktop/src-tauri` without introducing unverified crates. Zero source code copied from `87owo/PYAS` or unlicensed repositories.

## 4. Remaining Security Blockers
1. EV Authenticode signatures on release executables/installers (`E03-F03`, `E09-F03`, `E14-F05`) remain unavailable locally.
2. Pre-execution kernel minifilter blocking (`E06-F03`) remains `BLOCKED` pending WHQL/WDK driver sign-off.
3. CI `cargo-audit` & `cargo-deny` validation executes on GitHub Actions `rust` runner.
