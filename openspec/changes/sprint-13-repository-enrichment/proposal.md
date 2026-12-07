# Preserve scan evidence and make canary alerts safe

The repository is at alpha.7. The attached enrichment harness and the earlier reliability sprint both use `E15`. This delta uses `S13R` identifiers. `S13R-F03` and `S13R-F07` refer to the corresponding rows of the attachment.

## Scope

- Expose scan-time engine outcomes and generations using existing reports. Keep time bounds and latest evidence coherent when observations arrive out of order.
- Preserve the existing canary controls. Give each activation a unique inert marker, observe only that marker, and latch one change alert per activation. Preserve ordinary monitoring roots.
- Keep existing pipe shapes, engine decisions, database format, navigation, and app settings. The alert-only workflow observes changes reported by Windows. It does not capture reads, identify a process, or take remediation actions.
