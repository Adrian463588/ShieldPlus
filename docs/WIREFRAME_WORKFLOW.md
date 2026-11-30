# Design and wireframe workflow
Use supplied screenshots as functional reference, not pixel-copy branding. Original ShieldPlus design: Crayon illustrations, restrained soft clay depth, semantic security status, compact desktop layout. Read DESIGN.md.

1. BSA maps each feature ID to actor, flow, error states and screen.
2. Craft Anything (https://github.com/storytold/craft-anything) may inspect approved visible reference layouts. Verify installed CLI help/MCP tool list; record version and permitted input. Do not copy proprietary code or assets.
3. Use connected FigCraft MCP when present; otherwise use the verified local FigCraft CLI (`info`, `commands`, `run`, `render`, `export`) to create editable `.figcraft` frames. Figma MCP, ArtCraft, and Craft Anything are optional only when their connection/binary is verified. If design tools are unavailable, create local SVG/HTML wireframes and label the limitation.
4. Produce frames for Overview, Protection, Scan, Network, Privacy, Quarantine, Utilities, Activity, Settings; add first run, dialogs, partial scan, update failure, disconnected and empty states. Each feature links frame ID.
5. Design tokens: canvas #F7F5EF, surface #FFFFFF, ink #202B35, primary #2359B0, protected #17663C, warning #87530C, threat #A62632, dark #151B23. Validate contrast, spacing, focus, DPI, reduced motion.
6. Review with one anti-slop skill and accessibility checks. Real loading skeleton only; actual backend progress or indeterminate; hover/press 120–180 ms, transition 180–240 ms, breadcrumbs for nested views. No fake data in production.
7. Save wireframes/exported assets, editable source where supported, token file, design review and actual screenshots under revision folder. No claim of Figma delivery if no connected design workspace.
