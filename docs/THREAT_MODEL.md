# STRIDE threat model
| Asset / threat | Mitigation | Verification |
|---|---|---|
| IPC spoofing/elevation | Pipe DACL, client token/SID check, per-operation authorization, no arbitrary command | Unprivileged user denied admin actions; cross-session denied |
| Malicious file parser / DoS | Restricted workers, memory/time/archive depth/size bounds, queue backpressure | Oversize and malformed benign fixtures; service remains alive |
| Path traversal/reparse/TOCTOU | Handle-based identity, no unsafe link following, revalidate before mutation | Junction/symlink/race fixture in VM |
| Quarantine tampering | Restricted ACL, opaque names, integrity hashes, journaled state | Unauthorized read/write denied, crash recovery |
| Update supply-chain spoof/replay | Trusted keys, signed manifests, source pinning, generation monotonicity, atomic activation | Corrupt/expired/wrong-key/replayed bundle rejected |
| Firewall lockout | Transaction, own provider IDs, rollback, preserve OS protections | Simulated failed apply and reboot/uninstall |
| Privacy disclosure | Local storage, no upload, redacted logs, retention policy | Network capture and export review |
| Service stop or privilege misuse | SCM security, restart policy, health signal, narrowly scoped privileges | Service crash/restart, non-admin denied |
| Kernel deadlock/BSOD | Driver signing, verifier, HVCI, bounded callbacks, no UI dependency | Dedicated VM stress, dump analysis, independent review |
| False positives / data loss | Alert on uncertain, reversible quarantine, consent, no blind deletion | Benign corpus, restore integrity and collision test |
Residual risk: administrator or kernel compromise can defeat user-mode protections; offline signatures age; encrypted traffic and inaccessible files limit inspection. Do not claim tamper-proof or complete coverage.
