# Revision 19 — Verification Results (`v0.1.0-alpha.7`)

- `cargo fmt --all -- --check`: **PASS**
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: **PASS** (`No issues found`)
- `cargo test --workspace --locked`: **PASS** (`65 passed, 0 failed, 5 ignored` across 19 suites)
- `npm --prefix apps/desktop run typecheck`: **PASS**
- `npm --prefix apps/desktop run lint`: **PASS**
- `npm --prefix apps/desktop run test`: **PASS** (`9/9`)
- `.\scripts\build-release.ps1 -EvidenceDirectory target/release-evidence -ProductVersion '0.1.0-alpha.7'`: **PASS**
- `node .\scripts\generate-sbom.mjs target/release-evidence '0.1.0-alpha.7'`: **PASS** (`672` packages)
- Artifacts (`SHA256SUMS.txt`):
  - `shieldplus-desktop.exe`: `15,150,080` bytes (`b8bf0bd3...`)
  - `shieldplus-service.exe`: `29,193,728` bytes (`b40528eb...`)
  - `ShieldPlus_0.1.0-alpha.7_x64-setup.exe`: `10,067,793` bytes (`95004625...`)
  - `ShieldPlus_0.1.0-alpha.7_x64-portable.zip`: `14,428,957` bytes (`2dfa7700...`)
