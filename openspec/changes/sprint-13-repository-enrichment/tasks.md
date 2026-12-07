# Tasks

- [x] Map the deployed alpha.7 baseline and nine references to the attachment.
- [x] Verify persistence and watcher behavior with red–green tests on Windows.
- [x] Prototype and implement scan and canary evidence using existing design tokens.
- [x] Verify scan and canary regression on Windows and record [Revision 20 evidence](../../../revisions/Revision_20/ACCEPTANCE.md).
- [x] Reproduce installer file replacement with an active sidecar and add a preflight guard.
- [x] Confirm the packaged Windows upgrade, uninstall, and rollback scenarios in [Revision 21](../../../revisions/Revision_21/ACCEPTANCE.md).
- [x] Prevent concurrent portable/service corruption on a shared `data_dir` via exclusive `service.lock` (`Revision 22`), and verify 96-state `100%`–`200%` scaling & accessible control checks in `scripts/verify-ui-accessibility.mjs`.
- [ ] Complete interactive human acceptance for native Windows display scaling (`100%`–`200%`), Narrator/NVDA traversal, and interactive NSIS maintenance prompts (`NOT RUN — HUMAN VALIDATION REQUIRED` procedure in [Revision 22](../../../revisions/Revision_22/WINDOWS_MANUAL_ACCEPTANCE.md)).
- [ ] Verify Authenticode and record the alpha.8 publication decision. The signing identity for E14-F05 remains unavailable (`0` repo secrets, `0` local code-signing certs).
