# Revision 13 — Next-Phase Handoff

## Prerequisites for Full GA Release Gate Closure
1. **Elevated Windows VM Lab Validation**:
   - Run clean-VM install, wizard cancel, OS 200% DPI scaling, and tray close/reopen acceptance (`E00-F01`, `E00-F03`).
   - Run administrator-elevated integration tests for `E05-F01` (live Windows Firewall rule creation + packet drop + own-rule rollback preserving pre-existing policies) and `E05-F03` (`hosts` sinkhole write/revert).
   - Attach a disposable USB flash drive to verify `E04-F02` auto-scan cancellation on physical unplug and perform multi-day VM reboot/DST scheduler verification (`E04-F03`).
   - Load `extensions/shieldplus-browser` unpacked in Chromium/Edge to validate `E05-F04` DNR blocking and service-disconnected badge telemetry.
2. **Code Signing & Packaging**:
   - Install WiX Toolset when MSI packaging is required (`tauri.release.conf.json` -> `["nsis", "msi"]`).
   - Obtain EV Authenticode certificates for `shieldplus-desktop.exe`, `shieldplus-service.exe`, and setup installers (`E03-F03`, `E09-F03`).
   - Rotate offline bundle signing keys from development keypair to protected CI HSM/offline key storage before shipping public signature/rule bundles.
3. **Kernel Driver & Independent Evaluation**:
   - Design, audit, test under HVCI/I/O stress, and WHQL-sign the WDK filesystem minifilter before claiming pre-access blocking (`E06-F03`).
   - Commission independent AV/endpoint testing (`E09-F04`) before publishing external efficacy claims.
