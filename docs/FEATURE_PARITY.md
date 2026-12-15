# Feature parity

Checked 2026-12-14. Compares the Codex desktop app (now inside the ChatGPT desktop app), the Claude Code desktop app (Code tab of Claude desktop) and Google Antigravity (the 2.x app; IDE extensions only where noted) as planning input. What Messy Bun does today is in [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md).

## Permanent native capability requirement

Messy Bun discovers and preserves existing native configuration for Codex, Claude Code and Antigravity wherever the runtime supports it and the active permissions have been qualified. This includes built-in and custom skills, plugins and extensions, MCP servers, hooks, native tools, custom agents, commands, project instructions, account and project configurations, models, reasoning settings and provider-specific features. Users should be able to reuse supported setup without reinstalling it.

Discovery uses provider-supported interfaces or safe local metadata. Discovery does not activate an extension, run a hook, connect an MCP server, copy credentials or grant permission. Account and workspace boundaries apply independently to each provider. Unsupported and restricted features remain visible as unavailable where appropriate. Claude's current restriction on skills and MCP is temporary until M14 can enforce approval and workspace boundaries. Dedicated integration management is MVP 2. [Runtime specifications](register/group-2-providers.md)

**Acceptance, per runtime.** A skill, plugin, MCP server, hook, custom agent, command and project instruction file that works in the provider's own tool also works from Messy Bun under a permission mode that allows it, or is shown as unavailable with the reason.

## How to read this

- **Yes / Partial / No**: found in the cited documentation.
- **?**: unverified. Not found in the pages checked. It does not mean the product lacks it.
- **Size**: work needed in Messy Bun. S is days, M one to two weeks, L more. These are rough estimates.
- **Reuse source** was chosen from file names and licences, not from a code review. Open the file before adopting it. **new** means build new. **native** means the provider already does it and Messy Bun only has to show or pass it through.
- Short paths under `references/`:
  - `em:` = `emdash/apps/emdash-desktop/src/core/` (Apache-2.0)
  - `hp:` = `happier/apps/` (MIT)
  - `cz:` = `cezar/packages/` (MIT)
  - `cx:` = `claudexor/packages/` (MIT)
  - `ad:` = `agent-deck/` (MIT, Go)
  - `ork:` = `orkestra/src/orkestra/` (Apache-2.0, Python)
  - `acp:` = `agent-client-protocol/` (Apache-2.0, Rust schema)
- Most reuse is TypeScript, Go or Python. The core must be Rust (D-003), so core items are ports, not copies.

## Areas

Each file holds the comparison tables and the sources for one area.

- [Chat and sessions](parity/chat-and-sessions.md)
- [Projects](parity/projects.md)
- [Editing and diff review](parity/editing-and-review.md)
- [Permissions and safety](parity/permissions.md)
- [Terminal, browser and preview](parity/terminal-and-browser.md)
- [Tasks, parallel agents and scheduling](parity/tasks-and-scheduling.md)
- [Accounts and usage](parity/accounts-and-usage.md)
- [Extensions, MCP and skills](parity/extensions.md)
- [Remote, mobile and settings](parity/remote-and-settings.md)

## Not verified

- Every **?** cell in the area files.
- Version-specific Antigravity and Codex details: parts of the changelogs, the Claude desktop page and other long pages were longer than what was read.
- Several Codex and Antigravity rows rest on search-result summaries of official pages (worktrees, remote connections, terminal, memories, browser, code review, subagents, usage limits, editor review), not a full read of the page.
- None of the three products was installed or tried. All claims about them are from documentation.
- Reuse sources were not opened or tested. Code graphs existed for only five reference repositories.
