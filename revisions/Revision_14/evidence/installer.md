# Local Windows package

The Windows x64 MSVC desktop build used source commit 1319a7b294b1c36789a80f5d1c451e1e16aa975c. The existing Tauri release configuration produced an NSIS package with the Windows service sidecar built previously in the same worktree. The packaging command exited 0. The exact artifacts were hashed using PowerShell Get-FileHash, and Get-AuthenticodeSignature returned NotSigned for each file.

| Artifact | Bytes | SHA-256 |
|---|---:|---|
| ShieldPlus_0.1.0-alpha.1_x64-setup.exe | 9,726,530 | 2a15cabe9d011b169e6ca3c06199ca239e2476cf7446eee51c7b6363f953077d |
| shieldplus-desktop.exe | 13,766,656 | f165fbd0a3a0c1af562c6a6bb06f801bb14c1c83bbfd989294e22bbe0c4e38e2 |
| shieldplus-service.exe | 28,776,448 | cc8d67e8d278c9cf78e73947e52b0dd2a9a58612a32c4263c982719d676e1c0a |

The package is local under `target/release/bundle/nsis/`. The workspace includes the raw local build log and the frontend SPDX inventory under `target/`. The version matches the existing development profile. Production release acceptance still requires signed artifacts, clean install and lifecycle evidence, dependency and license review, a complete SBOM and approval.

The development host has Windows Sandbox disabled. Product installer lifecycle validation remains pending on an isolated Windows environment.
