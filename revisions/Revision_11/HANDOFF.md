# Handoff

The current release is the [source preview](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.1). See the [development installer instructions](../../docs/RELEASE.md) and the [live review](ACCEPTANCE.md) for the scope of validation.

The Sprint 1 critical path is the restricted SCM service, authenticated local transport and job persistence owned by the service. This boundary also gates scope authorization for Full/Custom Scan and the quarantine vault. Multi-engine readiness and update acceptance require a reviewed rule source, an authenticated generation policy and rollback evidence. Extending the current in-process Tauri writer would leave these production dependencies unresolved.

Sprint 2 depends on the same service and scanner. Native acceptance needs service restart and UI reconnection, benign filesystem activity, a physical USB device, missed-schedule tests and resource measurements. The Windows hosted installer test covers only the foundation package lifecycle.
