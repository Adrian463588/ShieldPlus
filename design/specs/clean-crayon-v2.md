# ShieldPlus Clean Crayon Design Specification (v2)

Status: Active target design aligned with `Target desain akhir ShieldPlus` and Microsoft Windows Design Guidelines.

## Visual & Copy Rules
- **8 primary sidebar items only:** `Dashboard`, `Protection`, `Scan`, `Firewall`, `Privacy`, `Utilities`, `Activity`, `Settings`.
- **Plain-language UX writing:** Never surface internal implementation names (`Rust`, `Tauri`, `IPC`, `YARA-X`, `ClamAV`, `SQLite`, `SCM`) on primary overview screens; keep engine/service versions in `Settings > Diagnostics` and `About`.
- **Anti-AI-Slop constraints:**
  - Zero decorative eyebrow labels above page titles.
  - Zero marketing taglines or promotional slogans on main surfaces.
  - Zero fake metrics, zero 3-stat counter blocks, zero nested cards inside cards.
  - Breadcrumbs appear ONLY inside nested detail views (e.g., `Scan / Results`, `Protection / Exclusions`, `Activity / Report`).
  - Hand-drawn crayon shield illustration appears on the Dashboard status banner and empty states.
  - Restrained soft clay inset depth applies ONLY to the Dashboard status banner and primary action controls.

## Dashboard Structure
1. **Protection status banner:** Crayon shield mark (semantic: unknown/muted when service disconnected, amber when degraded/stale, red when threat requires action, green ONLY when service + engines + monitoring are actively verified), short status heading, 1-line truthful state subtitle.
2. **Scan your computer:** 3 compact horizontal action tiles (`Quick scan`, `Full scan`, `Custom scan`) with consistent stroke icons.
3. **Protection & updates summary list:** Clean rows (`Real-time protection`, `USB protection`, `Firewall`, `Virus updates`) displaying current backend state on the right and chevron navigation to the owning section.
