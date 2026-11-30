# Removable Storage Auto-Scan

Requirement ID: E04-F02 (canonical acceptance in docs/PRD.md).

The service registers for supported storage-device notifications and enumerates devices already connected at startup. It resolves stable device and volume identities, identifies supported mounted storage, waits for readiness, applies the configured scan policy, and starts a real scanner job. Duplicate arrival, multiple partitions, drive-letter changes, locked volumes, unsupported filesystems, removal, and reconnect are explicit states. The service never runs autorun or executable content.

A volume is Clean only after complete required-engine coverage. Removal, inaccessible content, cancellation, or engine failure yields a non-clean partial/unknown state. Acceptance requires physical removable media in an authorized Windows test environment.
