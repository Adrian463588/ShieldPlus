# Handoff

This revision is a GitHub repository and source-release bootstrap, not antivirus implementation. The workspace still has no Git metadata until its prepared PR is merged and synchronized back.

## Release checklist

1. Stage and inspect only intended files; confirm `.gitignore` excludes local browser profiles, nested duplicate archives, and native sandbox profile data.
2. Scan staged content for credentials and personal paths without printing any matches to shared logs.
3. Commit the import/version/docs change on a task branch, push, open a PR, and wait for both required Windows CI jobs and audits.
4. Fix verified PR failures; do not bypass CI. Merge only after required checks pass.
5. Synchronize the merged source and Git metadata back to the requested workspace.
6. Create `v0.1.0-alpha.1` as a GitHub prerelease with no binary asset; verify GitHub's generated ZIP and release page.
7. Confirm the README's top download link resolves and update evidence/statuses with actual commit, PR, workflow, tag, and release IDs.

Keep Sprint 1/2 acceptance blocked. The next engineering work remains the P0 service, persistence, production scanning and remediation foundations recorded in Revision_05.
