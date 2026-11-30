# ShieldPlus project constitution

Status: proposed in Revision 03; product-owner approval pending.

## Mission

Build a free, open-source, local-first Windows 11 x64 endpoint security suite. Sprint 0 establishes governance, architecture, design, and a minimal desktop shell. It does not claim antivirus protection.

## Product boundaries

- Keep Microsoft Defender, Windows Security, UAC, Secure Boot, HVCI, and Windows Firewall enabled.
- No mandatory account, cloud reputation, telemetry, advertising, subscription, VPN, or remote file upload.
- Separate the unprivileged Tauri UI, authenticated Windows service, isolated scan workers, and the sole SQLite writer.
- User-mode monitoring is observation and reconciliation; it is not pre-access enforcement.
- Report `Unknown`, `Unsupported`, `Degraded`, partial coverage, and stale state explicitly. `Clean` requires all required engines to complete.
- Do not run live malware on a personal host. Use approved benign fixtures in an isolated Windows VM.

## Engineering rules

- Keep domain types independent of Tauri, SQLite, and Win32. Put Windows FFI in adapters.
- Use typed contracts, least privilege, bounded work, explicit errors, and validation at every trust boundary.
- Avoid arbitrary shell or SQL from the UI, caller-supplied identity, unrestricted privileged paths, and unchecked panics on untrusted input.
- Prefer the smallest verified dependency set. Pin versions in lockfiles and review licenses before distribution.
- Maintain one authoritative product baseline in `docs/PRD.md`; OpenSpec holds proposed deltas, not competing copies.
- Preserve prior revision evidence. Report only checks actually run and retain raw commands, exit codes, and outputs.

## UX rules

- Use an original Professional Crayon / restrained Soft Clay identity. Reference screenshots inform task hierarchy only.
- Use semantic labels and text with security colors; never use color or a shield icon alone to imply safety.
- Use accessible native controls, keyboard navigation, visible focus, reduced motion, and truthful loading/empty/error/offline states.
- Prototype content must be labelled as demonstration content. No fabricated counters, fake progress, fake service health, or dead controls presented as working security features.

## Acceptance and release

- A requirement is `VERIFIED` only with a command/scenario, exit code, OS, fixture, expected and actual result, evidence path, and review.
- Keep product-owner approval, security review, and QA acceptance separate.
- Do not ship or advertise standalone protection until compatibility, efficacy, driver, update, and release gates pass.
