# Toolchain and availability

| Tool | Observed version/status | Evidence / notes |
|---|---|---|
| Windows | `10.0.26300.9974` | `rtk cmd /c ver`, exit 0. |
| rustc / Cargo | `1.100.0` | Both version commands passed. |
| Node / npm | `v24.11.0` / `11.6.1` | Both version commands passed. |
| Cargo dependencies | Lockfile-pinned; `npm ci` installed 216 packages | npm audit summary reported 0 vulnerabilities at install time. |
| `cargo-audit` | Unavailable | `cargo audit --version` reported no such Cargo subcommand. |
| `cargo-deny` | Unavailable | `cargo deny --version` reported no such Cargo subcommand. |
| ClamAV runtime | Unavailable at expected paths | `C:\Program Files\ClamAV\clamscan.exe` and `D:\Antivirus\database` absent. |
| FigCraft | Local CLI available earlier in this task | Existing approved frame/tokens reused; no new design export. |
| Native UI automation / service test | NOT RUN | No evidence for `tauri-driver`, service installation, or lifecycle test in this slice. |

Unavailable tools were not installed as part of this narrow persistence change.
