# Roadmap
| Sprint | Outcome | Exit gate |
|---|---|---|
| 0 | Constitution and product baseline; architecture/security contracts; competitor/UX research; all-screen wireframes, MVP designs and prototype; minimal Rust/Tauri shell; CI/tool inventory; feasibility review | FND-01–FND-07 reviewed; Windows shell build and applicable UI/contract checks pass; no antivirus feature claim |
| 1 | Runtime onboarding, actual on-demand scans, quarantine, verified definitions, tray/settings | E00–E03 MVP slice; G1, relevant G6/G8; Defender-complementary alpha |
| 2 | Windows service monitoring, USB, scheduled scans, resource profiles | G2 and G9; no on-access claim |
| 3 | Firewall, DNS, optional browser protection | G3, rollback and coexistence |
| 4 | Behavioral monitoring, ransomware, cryptomining, minifilter feasibility | G4; driver signing and HVCI gates separate |
| 5 | Privacy, vulnerability inventory, advanced detection research | evidence per capability; explicitly unsupported features |
| 6 | Cleanup, shredder, WUA/driver updates | G5; no destructive defaults |
| 7 | Signed releases, compatibility, independent audit, advanced driver if approved | G6–G10; standalone only after all relevant gates |
No fixed dates without team estimates. Prioritize protection correctness over utility breadth. Split each sprint into vertical slices. Defer optional local ML, custom secure browser, rootkit/ELAM until evidence and resources justify them.

Priority is scoped to the feature's release slice: P0 features in S2–S7 are mandatory for those slices, not for the S1 MVP. MVP excludes firewall enforcement, continuous monitoring, native on-access protection, system maintenance, and standalone replacement claims.


## Revision 02 alignment
Canonical product feature IDs and business rules: [PRD](PRD.md); architecture and proposed ERD extensions: [ARCHITECTURE](ARCHITECTURE.md); [traceability](REQUIREMENTS_TRACEABILITY.md). Use [agent tool registry](AGENT_TOOLCHAIN.md), [revision workflow](REVISION_WORKFLOW.md) and [wireframe workflow](WIREFRAME_WORKFLOW.md) for current governance. Historical baseline remains intact; proposed schema/IPC additions require approved migration/change delta before implementation.
