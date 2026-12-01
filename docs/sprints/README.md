# ShieldPlus sprint execution plans

These plans are based on the Revision 02 PRD and requirement IDs. Use the [canonical requirements traceability matrix](../REQUIREMENTS_TRACEABILITY.md) and revision reports for current status.

## Usage
Start with the corresponding execution prompt and PRD. Read root AGENTS.md, the canonical docs and prior evidence. Check the current sprint's entry criteria before starting dependent work. Record new evidence in the next numbered revision.

| Sprint | Epic | Entry | Exit |
|---|---|---|---|
| [0](Sprint_00/PRD_SPRINT_00.md) | E00 and FND: foundation and design | Audit repository and baseline. | Verify the scaffold and design. Track production install and service lifecycle separately. |
| [1](Sprint_01/PRD_SPRINT_01.md) | E01–E03: local antivirus | Sprint 0 foundation accepted. | Verify real scan modes, multi-engine results, service IPC, quarantine and trusted updates on Windows. |
| [2](Sprint_02/PRD_SPRINT_02.md) | E04: background protection | Sprint 1 P0 criteria pass. | Verify service recovery, monitoring, physical USB, scheduling and resource limits on Windows. |
| 3 | E05 Firewall, Network Monitoring & Web Protection | Windows Firewall tetap aktif; policy Sprint 2, IPC dan scanner stabil. | Firewall enforcement terbukti pada endpoint nyata, DNS dan extension hanya diklaim sesuai cakupan; tidak ada rule asing yang berubah. |
| 4 | E06 Ransomware, Behavioral Detection & Advanced RTP | E01–E05 lolos regression; file identity, quarantine journal, bounded queues dan service recovery sudah berfungsi. | Behavioral detection terbukti dengan benign fixture; native RTP hanya VERIFIED jika semua gate driver lulus, jika tidak dipisahkan sebagai BLOCKED. |
| 5 | E07 Privacy, Vulnerability & Advanced Security | E05 DNS/browser dan E06 telemetry memiliki status capability yang jelas; signed feed pipeline tersedia. | Privacy dan vulnerability findings memiliki bukti/coverage; unsupported advanced features tidak aktif dan tidak diklaim. |
| 6 | E08 System Optimizer, Shredder, Windows & Driver Update | Service authorization, action journal, update verification dan UI confirmation pattern stabil. | Maintenance actions terbukti aman pada fixtures; WUA/driver real installation hanya VERIFIED bila benar-benar diuji. |
| 7 | E09 Production Hardening, Assurance & Release | Semua P0 sprint sebelumnya diverifikasi; backlog residual risk disetujui; signing/independent review tersedia atau release dibatasi. | Release candidate passes mandatory gates; public publishing only after approval; standalone status remains BLOCKED unless separate assurance gate passes. |
| [8](Sprint_08/PRD_SPRINT_08.md) | E10 Ollama | Existing desktop and local runtime. | Verify model discovery, inference, consent and resource limits. |
| [9](Sprint_09/PRD_SPRINT_09.md) | E11 Assistant actions | Typed model and service boundaries. | Verify actual operations and user confirmation. |
| [10](Sprint_10/PRD_SPRINT_10.md) | E12 Defensive detection | Actual scanner and reference inventory. | Verify evidence integrity, provenance and applicable detection coverage. |
| [11](Sprint_11/PRD_SPRINT_11.md) | E13 Maintenance | Existing utility and read-only Windows adapter boundaries. | Verify actual data, preview scope and approved operations. |
| [12](Sprint_12/PRD_SPRINT_12.md) | E14 Release | Applicable regression and security gates. | Validate native Windows packaging, lifecycle, signing and approval. |

Current verification and outstanding gates for Sprints 8–12 are recorded in [Revision 14](../../revisions/Revision_14/ACCEPTANCE.md). The sprint PRDs describe targets and prerequisites.

The Sprint 8–12 planning references are the [master prompt](MASTER_PROMPT.md), [reference inventory](REPOSITORY_GAP.md) and [toolchain research](TOOLCHAIN_RESEARCH.md).

## Release decision
- P0 failure, critical security issue, unresolved data-loss risk, unverified installer or missing required signature → no public production release.
- Complementary release only if applicable safety gates pass, Defender remains enabled, limitations disclosed, and PO/security owner approves excluded/gated features. Native RTP unavailable does not imply full replacement; no standalone claim.
- Standalone antivirus release requires applicable Windows platform integration, signed compatible driver if used, independent security and detection evidence, false-positive analysis, and product/security approval. No promise of parity or certification. Signing and independent review may cost money.
- Release manifest must enumerate included, unavailable and gated capabilities; don't ship unsupported toggles as active. No auto publish. Evidence status starts NOT RUN.

## Shared planning
Read [cross-sprint traceability](TRACEABILITY.md) and each sprint PRD. Effort/time estimates and owners remain pending discovery. Native driver and external integrations may be blocked by hardware, platform policy or signing access. Tool names are candidates, not verified installations. Upstream sources are linked per PRD; some candidate tools inherited from Revision 02 have unverified identity or availability (notably underscore_party).
