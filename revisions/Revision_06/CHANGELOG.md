# Revision 06 change log

- Replaced the stale root README with a source-preview README, build instructions, capability limits, project links, and top-of-file release download link.
- Added `LICENSE`, `CONTRIBUTING.md`, root `SECURITY.md`, and a GitHub pull request template.
- Aligned Rust, npm, lockfile, and Tauri application versions to `0.1.0-alpha.1`.
- Added exclusions for the nested historical archive, generated profiles, and private native test data.
- Updated canonical release/master-spec licensing notes to match the existing GPL-3.0-or-later Cargo declaration while retaining third-party distribution review gates.
- Added the commit, push, pull request, check, and merge policy to root `AGENTS.md` per repository-owner instruction.
- Prepared Revision_06 repository and source-release evidence.
- Corrected the one-character `actions/setup-node` SHA typo found by the first GitHub Actions run.
- Refined `cargo-deny` based on its first CI report: added the explicit Cranelift `Apache-2.0 WITH LLVM-exception` expression and versioned local path dependencies without weakening ban rules.
- Merged PR #1 as `1de5bb59143aaadc5a6d90c1e00477dc4736a922` after both Windows CI jobs and GitGuardian passed.
- Protected `main` with required pull requests, strict `rust`/`desktop` checks, conversation resolution, linear history, and disabled force-push/deletion.
- Published the source-only prerelease `v0.1.0-alpha.1`; verified its README-linked ZIP returned HTTP 200 and recorded final acceptance evidence.
