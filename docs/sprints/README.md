# ShieldPlus — Sprint 03–07 execution pack
Status: Proposed; no implementation, test, certification or release performed. Baseline: ShieldPlus Revision 02 PRD and RTM (existing 42 feature IDs), with Sprint 0–2 conversation scope preserved. This pack covers all 22 feature IDs E05–E09, not a replacement for AGENTS.md or canonical PRD.

## Usage
Copy Sprint_03 through Sprint_07 into the repository's planning folder (e.g. docs/sprints/). Start from the corresponding PROMPT file; its sibling PRD is the sprint contract. The coding agent reads root AGENTS.md, canonical docs and prior evidence, then allocates next revisions/Revision_NN. Do not automatically mark previous sprints complete or execute all sprints at once.

| Sprint | Epic | Entry | Exit |
|---|---|---|---|
| 3 | E05 Firewall, Network Monitoring & Web Protection | Windows Firewall tetap aktif; policy Sprint 2, IPC dan scanner stabil. | Firewall enforcement terbukti pada endpoint nyata, DNS dan extension hanya diklaim sesuai cakupan; tidak ada rule asing yang berubah. |
| 4 | E06 Ransomware, Behavioral Detection & Advanced RTP | E01–E05 lolos regression; file identity, quarantine journal, bounded queues dan service recovery sudah berfungsi. | Behavioral detection terbukti dengan benign fixture; native RTP hanya VERIFIED jika semua gate driver lulus, jika tidak dipisahkan sebagai BLOCKED. |
| 5 | E07 Privacy, Vulnerability & Advanced Security | E05 DNS/browser dan E06 telemetry memiliki status capability yang jelas; signed feed pipeline tersedia. | Privacy dan vulnerability findings memiliki bukti/coverage; unsupported advanced features tidak aktif dan tidak diklaim. |
| 6 | E08 System Optimizer, Shredder, Windows & Driver Update | Service authorization, action journal, update verification dan UI confirmation pattern stabil. | Maintenance actions terbukti aman pada fixtures; WUA/driver real installation hanya VERIFIED bila benar-benar diuji. |
| 7 | E09 Production Hardening, Assurance & Release | Semua P0 sprint sebelumnya diverifikasi; backlog residual risk disetujui; signing/independent review tersedia atau release dibatasi. | Release candidate passes mandatory gates; public publishing only after approval; standalone status remains BLOCKED unless separate assurance gate passes. |

## Release decision
- P0 failure, critical security issue, unresolved data-loss risk, unverified installer or missing required signature → no public production release.
- Complementary release only if applicable safety gates pass, Defender remains enabled, limitations disclosed, and PO/security owner approves excluded/gated features. Native RTP unavailable does not imply full replacement; no standalone claim.
- Standalone antivirus release requires applicable Windows platform integration, signed compatible driver if used, independent security and detection evidence, false-positive analysis, and product/security approval. No promise of parity or certification. Signing and independent review may cost money.
- Release manifest must enumerate included, unavailable and gated capabilities; don't ship unsupported toggles as active. No auto publish. Evidence status starts NOT RUN.

## Shared planning
Read [cross-sprint traceability](TRACEABILITY.md) and each sprint PRD. Effort/time estimates and owners remain pending discovery. Native driver and external integrations may be blocked by hardware, platform policy or signing access. Tool names are candidates, not verified installations. Upstream sources are linked per PRD; some candidate tools inherited from Revision 02 have unverified identity or availability (notably underscore_party).
