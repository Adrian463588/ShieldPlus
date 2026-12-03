# Revision 17 — Sprint 15 Overview (`v0.1.0-alpha.5`)

- **Branch**: `fix/sprint-15-uac-scan-firewall-ai`
- **Base**: `main` @ `13474b8` (`v0.1.0-alpha.4`)
- **Feature IDs**:
  - `E17-F01` (Mandatory `requireAdministrator` UAC launch manifest, `LocalSession` user-SID pipe SDDL & `RuntimeStatus.serviceElevated`)
  - `E17-F02` (Inline Smart-Cache streaming progress in `run_scan_pipeline`, `4`-scan UI parity & tray auto-start)
  - `E17-F03` (Firewall quoted/invalid path validation, `InvalidInput` vs `Unauthorized` mapping & safe profile enablement)
  - `E17-F04` (Fast capability probing for 17+ Ollama models, HTTP 400 fallback preserving `think: false`, non-empty chat recovery & action auto-connect)
- **Methodology**: OpenSpec (`openspec/changes/sprint-15-uac-scan-firewall-ai`), Spec Kit traceability, Superpowers TDD (`RED-GREEN-KEEP`), Andrej Karpathy surgical changes, Ponytail simplicity.
