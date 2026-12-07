# Plan

1. Pin the published alpha.7 setup and desktop digests. Start the installed baseline service and connect to its actual pipe in a disposable Windows runner.
2. Confirm that an active sidecar can prevent a safe install. Add the guard to the existing NSIS template through its supported hooks, retaining the installed service and profile.
3. Check both refusal paths, retry after the sidecar stops, and verify database usability after rollback. Run the existing Windows and frontend regressions.
4. Compare the candidate version and signatures with the release policy. Update README, changelog, and acceptance evidence. Treat signing, portable concurrency, native DPI and other unrun scenarios according to their recorded evidence.
