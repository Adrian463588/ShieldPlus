# Sprint 08–12 acceptance

The baseline is the merged Sprint 7 source at d3c81b8. Feature statuses describe the full acceptance criteria in the [sprint PRDs](../../docs/sprints/README.md). A passing subset is recorded in the evidence column. A successful unsigned build does not satisfy the signed distribution gate.

| Requirement | Status | Evidence or remaining gate |
|---|---|---|
| E10-F01 Discovery | NOT RUN | Ollama 0.40.19 answered and the desktop listed its models. Native stopped and missing installation scenarios remain open. |
| E10-F02 Model picker | VERIFIED | Native release desktop listed 17 eligible models and preserved its selection after refresh. The Windows user or machine environment declares a custom model directory. |
| E10-F03 Local chat | NOT RUN | Native gemma3:1b replies completed and Stop cancelled an active stream. The full malformed response, model deletion and restart matrix remains open. |
| E10-F04 Model download | BLOCKED | Verified catalog size and model disk location at runtime, download progress and cancellation acceptance remain open. |
| E10-F05 Cloud | NOT RUN | Native UI refused an unapproved request. Entitlement, actual cloud reply and egress verification remain open. |
| E10-F06 Limits and compatibility | NOT RUN | Fixed caps and tool support policy implemented. Model matrix, resource contention and local egress verification pending. |
| E11-F01 Assistant panel | NOT RUN | Native panel, bilingual action card and focus return exercised. Full keyboard, assistive technology and DPI scenarios pending. |
| E11-F02 Typed intent | NOT RUN | Rust validates allowed, parameterless proposals and bilingual shortcuts. Native model compatibility matrix pending. |
| E11-F03 Scan | NOT RUN | Native quick proposal was cancelled before dispatch. The custom proposal opened actual target entry. Confirmed assistant runs and active job controls require full native regression. |
| E11-F04 Maintenance | BLOCKED | Assistant opens existing previews and update views. Signed application install/update workflow remains gated. |
| E11-F05 Reports | NOT RUN | UI opens existing dashboard and persisted scan history. Actual route and report regression pending. |
| E11-F06 Authorization | NOT RUN | Unknown and parameterized tool call tests. Full prompt, window boundary and operation authorization acceptance pending. |
| E11-F07 Conversation | NOT RUN | In-memory history, clear, errors and reviewed suggestions exercised. Broader keyboard, clarification and localization regression pending. |
| E12-F01 Reference audit | VERIFIED | [Ten snapshot and license observations with local dispositions](REFERENCE_AUDIT.md). |
| E12-F02 Host integrity | NOT RUN | Native same-path comparison detected a benign file edit. Persistent baselines, audited approvals and monitoring are open. |
| E12-F03 Infostealer indicators | NOT RUN | Synthetic alert-only canary remains a research candidate. |
| E12-F04 Static inspection | NOT RUN | Native PE header and embedded-signature lookup ran on the Windows command executable. Signed/unsigned/catalog/archives fixture matrix pending. |
| E12-F05 Correlation | NOT RUN | Existing scanner origin retained. Behavioral correlation and independent coverage evidence are open. |
| E12-F06 Advanced research | NOT RUN | Defer additional engines and drivers pending a measured gap. |
| E13-F01 Cleanup | NOT RUN | Existing preview remains in use. New categories and authorized user/service scope review remain open. |
| E13-F02 Storage analyzer | NOT RUN | Existing UI and service retained. Expanded aggregation and cancellation remain open. |
| E13-F03 Startup review | NOT RUN | Existing manager retained. Reversible coverage and impact evidence pending. |
| E13-F04 Resource samples | NOT RUN | Native UI displayed real CPU, RAM and local disk capacity. GPU and temperature report unavailable. |
| E13-F05 Software inventory | NOT RUN | Native UI displayed 512 bounded uninstall records. Approved update applicability remains open. |
| E13-F06 Safety and parity | NOT RUN | Assistant delegates privileged changes to established UI confirms. Full operation and contention regression pending. |
| E14-F01 UI | NOT RUN | Existing tokens and editable FigCraft assets reused. Across-screen native DPI and accessibility matrix pending. |
| E14-F02 Regression | NOT RUN | Windows workspace 42 passed, frontend 5 passed, native smoke passed and four opt-in ClamAV tests passed. Full G1–G9 and native feature acceptance remain open. |
| E14-F03 Security review | BLOCKED | Independent review, full prompt-injection acceptance, dependency and installer boundary evidence required. |
| E14-F04 Performance | NOT RUN | Model latency smoke is distinct from the requested whole-process and concurrent benchmarks. |
| E14-F05 Packaging | BLOCKED | Local NSIS x64 development build completed. Authenticode key and isolated install/upgrade/rollback/uninstall matrix required. |
| E14-F06 Release evidence | BLOCKED | Frontend SPDX generated. Rust and bundled component SBOM, product approval and signed artifact manifest are required before production publication. |

See [Windows tests](evidence/test-results/windows-smoke.md) and [performance](PERFORMANCE_REPORT.md).
