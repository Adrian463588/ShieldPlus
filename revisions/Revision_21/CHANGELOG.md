# Changes

- `9c63eb4` adds the alpha.7 to alpha.8 lifecycle scenario to the existing Windows release workflow.
- `7e11854` adds the sidecar guard and requires the package version and Authenticode to pass before release publication.
- `da8b5d1` adds optional bundle expiration (`expiresAtUnixSeconds`), Activity `canary`/`integrity` filters, and grounded AI evidence summaries.
- `a79c7a1` verifies S13R-F04 feed lifecycle, S13R-F05/F06 PE & timeline matrices, S13R-F08 quarantine tamper/journal recovery, and S13R-F11 AI safety boundaries.
- `74bcfeb` verifies NSIS-installed desktop + exact service hashes across `Release` run `47609827173` and `Foundation CI` run `47609830142`. Public download links continue to resolve to alpha.7 pending Authenticode signing (`E14-F05`).
- `efe8731` restores priority for explicit latest-scan requests in both supported languages and uses record IDs in place of local paths for integrity summaries.
- `e3687c6` recognizes latest-scan requests that name a scan type, preserves explicit cancellation, and keeps legacy canary paths out of assistant summaries.
- `fbe2387` makes the Windows integration fixture wait for an observed readiness file and a real burst alert.
