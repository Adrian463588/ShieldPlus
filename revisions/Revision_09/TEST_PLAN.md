# Test plan

| Scenario | Method | Status |
|---|---|---|
| Page is capped, newest first, stable when timestamps tie, and `hasMore` is accurate | Rust SQLite unit test with 27 persisted reports | VERIFIED |
| Page index above supported bound is rejected | Rust SQLite unit test | VERIFIED |
| Report lookup returns actual persisted report or `None` | Rust SQLite unit test | VERIFIED |
| Tauri command names and typed arguments match the frontend client | Vitest IPC client test | VERIFIED |
| Native Activity History reads an empty local database and renders empty state | Windows Tauri release executable smoke | VERIFIED |
| Non-empty list and selected report detail in native Tauri | Requires a non-production seeded DB fixture | NOT RUN |
| History-store failure while runtime health succeeds | Native negative test | NOT RUN |
| Actual ClamAV scan and saved findings through the frontend | Requires configured ClamAV and database | NOT RUN |
| Keyboard, screen-reader, DPI, 1024×640 responsive, and dark/light review | Broader UI acceptance | NOT RUN |
