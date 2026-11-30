# Revision 04 plan

## Objective

Connect the first local Quick Scan path to the existing Tauri UI while preserving the approved design and reporting incomplete engine coverage honestly. The slice is implemented and verified in debug configuration; Sprint 1 remains unaccepted.

## Acceptance IDs

E00-F02, E01-F01, E01-F05, E01-F06. Remaining E00–E03 Sprint 1 requirements stay open.

## Work order and outcome

1. Define verdict and coverage contracts; implemented and tested.
2. Integrate bounded ClamAV execution and a test-only YARA-X rule; implemented, with native benign Quick Scan evidence. No production rules or release engine packaging.
3. Add versioned local persistence; NOT RUN because the service writer and ownership contract need to be implemented first.
4. Add typed Tauri commands/channel and connect Quick Scan UI; implemented for the in-process desktop slice only.
5. Run Rust/frontend checks and native benign scan; passed. Current-code cancellation rerun, native automation, and EICAR/isolated VM tests remain open.
6. Review licenses, security boundaries, resource cost, and evidence; limited independent scanner review and one idle sample complete, full audits blocked by absent tools and product components.

## Non-goals

No live malware, EICAR on this development host, update download/activation, quarantine, destructive action, service installation, firewall mutation, driver, or on-access claim. Stop at the Sprint 1 acceptance gate; prepare remaining work for Sprint 1 completion before Sprint 2 starts.
