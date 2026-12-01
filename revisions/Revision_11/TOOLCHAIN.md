# Toolchain

| Component | Observed use |
|---|---|
| Windows 11 Pro x64, build 26300 | Local development host. The native scanner used an isolated signature directory and benign files. |
| Rust and Cargo 1.100.0, Tauri CLI 2.13.0 | Locked Rust checks and development installer build. |
| Node 24.11.0, Vite 8.4.0, Vitest 5.1.2 | Locked frontend install, browser preview and checks. |
| ClamAV 1.5.3, CVD generation 28197 | Native adapter integration tests. FreshClam CLI provenance in [Revision 10](../Revision_10/TEST_RESULTS.md). |
| FigCraft CLI 0.19.0 and Playwright | Reopened editable storyboard and tested browser navigation and saved theme. |
| VirtualBox | Six configured VMs enumerated. No Windows 11 guest found. No Windows Sandbox executable found in System32. |
| GitHub CLI | Inspected and merged the Revision 10 evidence PR after successful checks. Foundation installer smoke is defined for a hosted Windows runner. |
