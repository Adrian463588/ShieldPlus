# UX research findings

## Method and limits

This is desk research, not user research. Inputs: the supplied Bitdefender screenshots (two dashboard captures are duplicates), public official support/product documentation, and the existing PRD/design docs. No participant interviews, usability sessions, field observations, or competitor installation were performed.

## Findings

1. The supplied dashboard places recommendations and recurring actions alongside a prominent safety statement. ShieldPlus should show the capability source and freshness before any overall status; it must not copy an unsupported “safe” claim.
2. The screenshots group protection, privacy, utilities, and settings under persistent navigation. ShieldPlus keeps this task grouping but uses a compact text-first rail and a narrow-screen screen picker.
3. Protection cards in the reference show toggles and “Open/Settings” actions. A toggle without an applied/pending/error source can misstate the system. Sprint 0 therefore shows `Unknown`, `Unsupported`, or `Not implemented` as text and has no protection toggles.
4. The screenshot notification count is unexplained and visually dominates. ShieldPlus shows an empty state until real local events exist; no fabricated badge or count.
5. Bundled VPN, banking, anti-theft, parental, cleanup, and promotion features do not all fit the local endpoint-security mission. They stay optional, later-sprint, or out of scope unless justified by the PRD.
6. The Windows Security UI is a coexistence baseline. Direct users to Windows-owned protection and preserve it; do not claim ShieldPlus replaces it.
7. Scan flows need a precise scope, coverage, permission result, skipped paths, cancellation behavior, and terminal report. A decorative progress meter without measured file counters is misleading, so the prototype has no fake progress.

## Pain points to address in product validation

- Users may confuse “feature exists in the menu” with “feature is active.” Keep availability and runtime status separate.
- Long protection catalogs can bury recovery actions. Keep scan, quarantine, history, and settings findable.
- “Clean” is difficult to interpret when an engine or path was unavailable. Surface coverage and errors before the verdict.
- Maintenance and shredder actions can cause data loss. Require exact preview, user confirmation, and media-specific limits before any implementation.

## Questions for Sprint 1 research

- Do Windows users understand `Unknown` versus `Unsupported` after a short copy test?
- Which scan scope terms match user expectations without overpromising coverage?
- Can users distinguish ShieldPlus UI status from Defender's own protection state?
- Which notification details aid action while redacting paths and personal data?

