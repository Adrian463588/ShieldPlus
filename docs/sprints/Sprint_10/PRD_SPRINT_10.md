# PRD Sprint 10 — Antivirus gap analysis & defensive detection

Status: Proposed | 1 December 2026 | Owner: TBD (PO/BSA) | Epic E12 | Windows 11 x64

## Objective
Menambah kemampuan yang benar-benar belum ada berdasarkan audit sepuluh referensi.

## Requirements and acceptance
| ID | Priority | Requirement | Acceptance / observable outcome |
|---|---|---|---|
| E12-F01 | P0 | Gap inventory | 10 repos dipetakan ke baseline E00–E11 dan source aktual; file/commit/license/test evidence, disposition reuse/repair/new/defer/reject. |
| E12-F02 | P1 | Host integrity | Baseline file/config yang dipilih user dengan hash dan signature metadata; perubahan benign dilaporkan dengan alasan; baseline approval/rebaseline audited. |
| E12-F03 | P1 | Infostealer indicators | Studi canary sintetis tanpa kredensial nyata, di lokasi fixture khusus; alert-only, attribution unknown bila tidak tersedia, no automatic process freeze. |
| E12-F04 | P1 | Static inspection | Metadata PE, Authenticode publisher/status, archive coverage, risk evidence; non-executing bounded parser, no verdict solely from unsigned file. |
| E12-F05 | P1 | Detection correlation | Gabungkan existing ClamAV/YARA-X/behavioral evidence, dedup dan provenance; rule version dan coverage; suspicious bukan detected tanpa evidence. |
| E12-F06 | P2 | Advanced research | Evaluasi Sigma/Suricata/ML classifier hanya jika gap dan budget jelas; offline fixtures, license, independent gate; driver/hypervisor/dynamic analysis defer. |

### Research-to-delivery
Wajib baca REPOSITORY_GAP.md; jangan install binary dari repos referensi. Pin commit, baca LICENSE dan README/source/tests secara read-only; threat-review dependency; bila no license atau guide/download-only, reference only. Tidak menganggap README sebagai hasil uji. Buat ADR untuk setiap kandidat accepted (user value, evidence, cost, false positives, privacy, rollback, dependency). Repair existing E01/E06/E07 bila sudah tercakup, jangan membuat scanner kedua. Implement P1 yang disetujui dan belum ada; bila sudah verified, re-use, catat duplicate. Host integrity hanya target yang diotorisasi, metadata minimum, no blanket monitoring personal content. No executable sample execution, injection into processes, kernel hooks, blanket kill, bypass or exploit. Existing signed minifilter gate tetap berlaku; no driver from third party unverified.

### UAT
Benign fixture file changed/unchanged/deleted, baseline tamper and unauthorized rebaseline, signed/unsigned known fixture, corrupt PE/oversize archive, benign canary access in disposable directory, unrelated workload no alert, stale signature/engine missing, correlation dedup, process identity unavailable, memory/time limits. Evidence detection provenance, false positives on benign corpus and coverage, before/after resource measurements. Alert/inspect only unless existing quarantine policy separately authorized. UI Protection > Advanced; simple labels; no claim rootkit or EDR parity.

## Tools / skills
sha2, windows WinVerifyTrust supported API, existing ClamAV/YARA-X, reviewed bounded PE parser only if justified; cargo-fuzz on benign parser inputs, cargo-audit/deny, EICAR/AMTSO, Graphify optional, security audit skill supplemental.

## Delivery plan
1. Inventory and dependency readiness, gap/risks, approve spec delta.
2. Implement smallest end-to-end slice behind existing capability checks; tests first for deterministic policy.
3. Complete remaining approved requirements, negative and regression tests, UX review.
4. Native Windows evidence, security review, rollback and handoff.

## Owners / dependencies
PO/BSA accepts scope; service/Windows engineer owns IPC and native operations; UI engineer owns interaction; QA/security independently verifies. Entry depends on applicable earlier verified requirements, not simply sprint number.

## Governance, definition of ready/done (berlaku setiap sprint)
- Baca AGENTS.md, PRD.md, ARCHITECTURE.md, IPC_CONTRACT.md, DATA_SCHEMA.md, DESIGN.md, SECURITY.md, THREAT_MODEL.md, TEST_PLAN.md, REQUIREMENTS_TRACEABILITY.md, AGENT_TOOLCHAIN.md dan evidence sprint sebelumnya. Audit source/build aktual; dokumen bukan bukti implementasi. Baseline commit dan pemilik dicatat; estimasi setelah discovery.
- Spec Kit untuk baseline/constitution; OpenSpec untuk proposal, design, spec delta, tasks dan validasi; Superpowers untuk plan, worktree, TDD, debugging, review dan verification. Jangan membuat tiga spesifikasi yang saling bertentangan. Ikuti REVISION_WORKFLOW; gunakan Revision_NN berikutnya yang tersedia.
- Pertahankan Rust/Tauri v2/React TS, service Windows berotorisasi, SQLite service sole writer, worker terbatas, ClamAV/YARA-X. KISS/YAGNI, DRY, SOLID, clean code; tidak menambah framework tanpa ADR. Tidak ada shell/SQL generik, tidak menonaktifkan Defender, tidak mengirim sampel/rahasia/path ke cloud. Tidak ada dummy production, tombol palsu atau hasil simulasi yang disebut aktual.
- Entry: kontrak dan dependency terkait stabil; bila belum, perbaiki atau tandai BLOCKED dan lanjut hanya slice independen. Exit: seluruh P0 yang applicable punya bukti Windows aktual, review independen, regresi, dokumentasi, rollback, dan sign-off PO/security. Semua status awal NOT RUN. Tidak ada auto publish/push; commit lokal setelah review. Tidak ada klaim standalone tanpa G10.
- Evidence: requirement -> task -> code -> test -> evidence -> status; catat commit, OS/build, hardware, model tag/digest, versi tools, waktu, exit code, expected/actual, log tersanitasi dan screenshot bila relevan. Status VERIFIED hanya untuk bukti nyata; FAILED/BLOCKED/NOT RUN tetap eksplisit. Fixture benign/EICAR di VM berizin, jangan unduh malware. Linux CI bukan bukti Windows.
- Toolchain: gunakan registry TOOLCHAIN_RESEARCH.md dan existing AGENT_TOOLCHAIN; pin commit/version dan license; inspect SKILL.md, permissions, smoke test. Jangan jalankan installer/script upstream tak ditinjau. Skills/MCP development-only, bukan runtime dependency.

## Checklist
- [ ] Actual inventory and spec delta approved
- [ ] Applicable P0 and agreed P1 implemented or explicitly blocked
- [ ] Native Windows positive/negative evidence and regression
- [ ] Security/privacy, UX and performance gates
- [ ] RTM, revision, rollback and handoff updated
