# Revision 10 tool inventory

| Tool | Observed version / configuration | Use | Status |
|---|---|---|---|
| Windows desktop host | Windows; edition/build not captured | Native Tauri UI and actual process execution | Used; OS build NOT RUN |
| Rust | `rustc 1.100.0`, Cargo `1.100.0` | Existing workspace and ignored scanner integration test | Used |
| ClamAV / FreshClam | `1.5.3` | Real signature database update and benign fixture scanning | Used |
| Tauri desktop | Existing repository shell and local Vite dev server | Native UI Quick Scan flow | Used; dev shell only |
| SQLite | Existing `scan-history.sqlite3` implementation | Read-only verification of isolated scan-job persistence | Used |
| Playwright / browser automation | Not used | Not required for this native evidence slice | NOT RUN |
| Windows Security Service / named-pipe IPC | Not implemented | Sprint 1/2 acceptance prerequisite | BLOCKED |
| YARA-X production rule bundle | Unavailable | Required for complete multi-engine verdict | BLOCKED |

No additional dependency was installed. No system ClamAV configuration, Windows security setting, service, or driver was changed.
