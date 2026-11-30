# Backend implementation status

No backend source changes were made in Revision 07. The existing code has a Tauri-process `AppState` with one active Quick Scan and one latest report held in memory. A Tauri command starts the configured ClamAV adapter on a blocking worker and streams actual adapter progress; cancellation is available for that in-process job. Runtime status reports protection `Unknown`, YARA-X `Unavailable`, and Windows service `NotImplemented`.

The existing YARA-X crate can compile a rule and scan bytes in an isolated test, but the production Quick Scan report marks YARA-X unavailable. There is no service lifecycle, durable job/event store, FreshClam activation, quarantine pipeline, or full/custom scanner workflow. These observations are not production acceptance.

### E05 firewall feasibility note

No firewall policy was changed. Microsoft documents `INetFwPolicy2` as the firewall-policy interface and notes that the Windows Firewall/ICS service must be running. The WFP documentation describes a user-mode management API and advises using user-mode management when standard filtering suffices; custom callout drivers are for filtering beyond built-in functionality. This supports evaluating a namespaced Windows Firewall rule adapter or user-mode WFP path before any driver work, but it does not select or validate an implementation. Sprint 3 still needs an ADR, admin/authorization model, effective-policy conflict handling, rule ownership and rollback tests.

Sources: [Microsoft `INetFwPolicy2`](https://learn.microsoft.com/en-us/windows/win32/api/netfw/nn-netfw-inetfwpolicy2), [WFP overview](https://learn.microsoft.com/en-us/windows/win32/fwp/about-windows-filtering-platform), [WFP callout driver considerations](https://learn.microsoft.com/en-us/windows-hardware/drivers/network/callout-driver-programming-considerations).
