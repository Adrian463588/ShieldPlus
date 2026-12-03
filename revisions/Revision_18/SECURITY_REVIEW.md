# Revision 18 — Sprint 16 Security Review (`v0.1.0-alpha.6`)

## Scope Reviewed
- `crates/shieldplus-windows/src/fs.rs` (`is_metadata_reparse_point`)
- `crates/shieldplus-storage/src/lib.rs` (`load_clean_smart_cache_map`, `upsert_smart_cache_batch`)
- `crates/shieldplus-scanner/src/{clamav.rs, pipeline.rs}` (single-pass discovery, ClamAV DB-load heartbeat, `15,000` batching, partial-scan Smart Cache)
- `apps/desktop/src-tauri/src/{pipe_client.rs, ollama.rs, backend.rs, main.rs}` (`10s` cold startup, `warm_ollama_model_at`, `keep_alive`)

## Security Controls & Invariants Verified
1. **No Reparse-Point / Junction Traversal**: `visit_discovery_path` preserves `fs::symlink_metadata` + `meta.file_type().is_symlink() || is_metadata_reparse_point(&meta)` on every visited entry, ensuring junctions and symbolic links are skipped and counted as `Skipped`.
2. **Fail-Closed Scan Verdicts Preserved**: Locking, I/O errors, or `>64 MiB` skipped files continue to mark the overall `ScanReport` as `ScanJobStatus::Partial` and `ScanVerdict::Unknown`. Only files that passed both `YARA-X` (clean, not detected/errored/excluded) and an error-free completed `ClamAV` chunk (or `YARA-X`-only clean files when ClamAV is absent, excluding any issue/detected path) are stored under the exact `generation_key` (which binds YARA generation, ClamAV DB signature version, and exclusion revision).
3. **Strict SHA-256 + Metadata Smart Cache Matching**: `scan_single_yara_candidate` verifies `file_identity`, `size_bytes`, `modified_unix_seconds`, and full `sha256` against cached records; timestamp-only bypasses are never permitted.
4. **Loopback-Only AI SSRF Protection**: `warm_ollama_model_at` delegates endpoint validation to `resolve_loopback_endpoint`, rejecting non-loopback / credentialed URLs (`ApiErrorCode::InvalidInput`) before network I/O (`warm_ollama_model_rejects_non_loopback_and_succeeds_for_loopback`). Cloud models (`:cloud` / `-cloud`) skip local prewarm safely.
5. **UAC Manifest & Defender Intact**: `shieldplus-desktop.exe` retains `requireAdministrator` (`WinError=740` non-elevated); Microsoft Defender, UAC, Secure Boot, HVCI, and Windows Firewall remain enabled.
