# Revision 16 — Handoff (`v0.1.0-alpha.4`)

- Delivered Sprint 14 fixes (`E16-F01`–`E16-F03`) resolving stale-service scan locking, Windows Firewall wildcard COM failure + non-admin UAC workflow + UI controls, and Ollama thinking-model latency/timeouts + rich assistant telemetry replies.
- Next steps: push `fix/sprint-14-scan-firewall-ai`, pass GitHub Actions CI (`rust`, `service`, `desktop`, `product-installer`), merge to `main`, push tag `v0.1.0-alpha.4`, and verify `release.yml` publishes all `0.1.0-alpha.4` installer and portable assets.
- Note for Windows host users who previously launched `0.1.0-alpha.2`: `v0.1.0-alpha.4` isolates its per-user pipe by version (`-v0_1_0-alpha_4`), so even if an older `shieldplus-service.exe` is still running, `0.1.0-alpha.4` launches and talks strictly to its own `0.1.0-alpha.4` service.
