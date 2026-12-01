# Toolchain research — 1 December 2026
## Popularity snapshot
[Skill Leaderboard](https://www.skillleaderboard.com/) data through 30 Nov 2026 (rank by repository popularity, not quality certification); [SkillsBench](https://www.skillsbench.ai/leaderboard) measures model/harness task outcomes, not these individual skill ranks. Select narrowly; no claim benchmark proves Windows safety.

| Rank | Candidate upstream | Use |
|---|---|---|
| 1 | https://github.com/mattpocock/skills | focused architecture review S8–10 |
| 2 | https://github.com/obra/superpowers | all sprint execution |
| 3 | https://github.com/multica-ai/andrej-karpathy-skills | surgical changes, assumptions |
| 5 | https://github.com/DietrichGebert/ponytail | KISS/YAGNI |
| 6 | https://github.com/nextlevelbuilder/ui-ux-pro-max-skill | S9/S11/S12 tokens/accessibility |
| 7 | https://github.com/Graphify-Labs/graphify | optional repo navigation S10 |
| 8 | https://github.com/garrytan/gstack | optional reviewer, avoid duplicated process |
| 10 | https://github.com/Leonxlnx/taste-skill | design critique |
| 11 | https://github.com/addyosmani/agent-skills | incremental verification optional |
| 12 | https://github.com/pbakaus/impeccable | primary UI audit |
| 18 | https://github.com/cloudflare/security-audit-skill | supplemental security review |
| 25 | https://github.com/emilkowalski/skills | motion review |
| 42 | https://github.com/phuryn/pm-skills | BSA/PRD prioritization |
| 48 | https://github.com/heydamir/unslop | anti-slop critique |

## SDD and MCP (candidates, not installed or benchmark-ranked)
- https://github.com/github/spec-kit — baseline; https://github.com/Fission-AI/OpenSpec — approved delta; Superpowers — delivery. Reuse installed versions.
- https://github.com/microsoft/playwright-mcp — dev browser UI, fixture only; https://github.com/upstash/context7 — public docs; https://github.com/github/github-mcp-server — read scoped repo metadata; https://developers.figma.com/docs/figma-mcp-server/ — optional design context. Native tauri-driver/Edge WebDriver required separately. No production assistant MCP or arbitrary filesystem access. No secrets/user data sent to external tooling.
- Each tool must have owner, source, SHA/version, license, reviewed instructions, permissions, smoke test and fallback recorded in revision TOOLCHAIN.md. Popularity is not approval; no auto install.

## Official technical sources
- https://docs.ollama.com/windows ; https://docs.ollama.com/api/tags ; https://docs.ollama.com/api/authentication ; https://docs.ollama.com/cloud ; https://docs.ollama.com/capabilities/tool-calling ; https://docs.ollama.com/capabilities/structured-outputs ; https://ollama.com/library/gemma4 ; https://docs.ollama.com/llms.txt (API index; verify version-specific endpoints).
- https://v2.tauri.app/security/capabilities/ ; https://v2.tauri.app/plugin/updater/ ; https://v2.tauri.app/develop/tests/webdriver/ ; https://learn.microsoft.com/en-us/windows/win32/api/_wua/ ; https://docs.clamav.net/ ; https://github.com/VirusTotal/yara-x ; https://www.eicar.org/ ; https://www.amtso.org/ ; https://www.w3.org/TR/WCAG22/ (existing/official reference candidates, confirm versions).
