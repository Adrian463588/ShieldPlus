# Revision 22 Handoff

- **Merged / Branch State**: All Sprint 00–13 + `S13R` capabilities and Revision 22 hardenings live on `0.1.0-alpha.8`.
- **Public Download**: Latest published prerelease remains [`v0.1.0-alpha.7`](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.7).
- **To Ship Signed `v0.1.0-alpha.8`**:
  1. Complete interactive checks in [`WINDOWS_MANUAL_ACCEPTANCE.md`](WINDOWS_MANUAL_ACCEPTANCE.md).
  2. Configure an approved EV Authenticode certificate + timestamp signing step in `.github/workflows/release.yml` (see [`docs/RELEASE.md`](../../docs/RELEASE.md)).
  3. Push tag `v0.1.0-alpha.8` only after signing succeeds so `Get-AuthenticodeSignature` passes before upload.
