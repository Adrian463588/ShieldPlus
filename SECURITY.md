# Security Policy

ShieldPlus is an active pre-release alpha (`0.1.0-alpha.8` candidate on `main`, `v0.1.0-alpha.7` latest published prerelease). Keep Microsoft Defender, Windows Firewall, UAC, and Secure Boot enabled alongside ShieldPlus.

## Reporting a Vulnerability

Please use the **Report a vulnerability** button in GitHub **Security → Advisories** to send a private report. Do not open a public issue or share exploit proofs of concept before coordinating a fix.

Include:
- Affected commit SHA or release tag and Windows 10/11 build
- Security impact and reproduction steps using benign fixtures
- Suggested mitigations if known

Never attach live malware, credentials, private logs, or unrelated personal data.

## Release & Signing Status

| Channel | Version | Signing & Support Notes |
|---|---|---|
| Published GitHub Prerelease | `v0.1.0-alpha.7` | NSIS installer and portable ZIP are currently unsigned (`NotSigned`). Verify downloads against `SHA256SUMS.txt`. |
| `main` Branch Candidate | `0.1.0-alpha.8` | Includes service profile locking (`service.lock`), indirect prompt-injection sanitization, signed-bundle expiry verification, and Restart Manager NSIS setup checks. Tagged publication remains blocked pending EV Authenticode code signing (`E14-F05` / `S13R-F10`). |

User-mode folder monitoring (`ReadDirectoryChangesW`) inspects files post-write and cannot substitute for a kernel minifilter driver (`E06-F03` deferred). Security reports are welcome across both the service and desktop shell; no formal SLA is implied during alpha development.
