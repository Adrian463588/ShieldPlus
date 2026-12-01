# Revision 11 plan

1. Reconcile the supplied Sprint 0–2 plans with canonical IDs. Reuse the existing design baseline and review the shell, install profile and CI under E00/FND.
2. Reproduce the ClamAV coverage regressions before changing the parser. Verify tracked warnings, errors, limit alerts and unexplained exit status. Exercise the real adapter with benign files and a local signature database on Windows.
3. Assess the shipped service and engine boundaries before enabling any background feature. Record the missing dependencies for E04.
4. Review each focused commit and verify the GitHub checks before merging. Preserve the source-preview release gate.
