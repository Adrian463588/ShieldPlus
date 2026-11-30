# Handoff

This revision is a GitHub repository and source-release bootstrap, not antivirus implementation. The workspace still has no Git metadata until its prepared PR is merged and synchronized back.

## Release checklist

1. Stage and inspect only intended files; confirm `.gitignore` excludes local browser profiles, nested duplicate archives, and native sandbox profile data.
2. Scan staged content for credentials and personal paths without printing any matches to shared logs.
3. The import/version/docs PR is #1. Its first desktop CI job exposed an invalid `actions/setup-node` SHA, now corrected to the official v7.1.0 commit. The first Rust deny check then identified a missing explicit Cranelift license expression and unversioned local path dependencies; both are corrected. Push the correction and wait for both Windows CI jobs and audits.
4. Fix verified PR failures; do not bypass CI. Merge only after required checks pass.
5. Synchronize the merged source and Git metadata back to the requested workspace.
6. Create `v0.1.0-alpha.1` as a GitHub prerelease with no binary asset; verify GitHub's generated ZIP and release page.
7. Confirm the README's top download link resolves and update evidence/statuses with actual commit, PR, workflow, tag, and release IDs.

Keep Sprint 1/2 acceptance blocked. The next engineering work remains the P0 service, persistence, production scanning and remediation foundations recorded in Revision_05.
