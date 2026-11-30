# USB and External Storage Status

Status: NOT IMPLEMENTED. E04-F02 is BLOCKED by Gate 0 and the absent Windows service.

No device-notification registration, current-volume enumeration, stable device identity, mount readiness, removable policy, USB scan job, progress, cancellation, history, or removal handling exists. The UI labels removable-device scanning Unsupported and does not show a device as safe.

The proposed design registers for device-interface changes, enumerates already-present interfaces at service start, and deduplicates notifications that race with enumeration. Microsoft documents both the missed-arrival startup case and the possible duplicate between registration and enumeration. Device callbacks must remain fast; scanning work belongs on the bounded worker queue. Arrival alone does not prove that a device contains a supported storage volume.

A removed, locked, encrypted, unsupported, inaccessible, cancelled, or partially scanned volume must not be shown as Clean. Autorun content is never executed.
