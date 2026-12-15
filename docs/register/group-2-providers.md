# Group 2. Native providers and accounts

[Module register](../MODULES.md). How to read an entry: **Now** is current status. **Reuse** names candidate files, their main dependencies and the method. **Accept** is the test that closes the module. Methods are Dependency, Copy, Extract, Bridge, Port and New.

The [permanent native capability requirement](../FEATURE_PARITY.md#permanent-native-capability-requirement) applies to M04, M05, M06, M08, M13 and M32. Discover and reuse existing native configuration where supported. Provider and account isolation and verified activation permissions apply independently to each capability.

### M04 Codex native integration
- **Native capabilities (MVP 1).** Keep Codex's own skills, plugins, MCP servers, hooks, custom agents, commands, project instructions and provider features wherever the active permission mode can safely allow them. Acceptance is in [FEATURE_PARITY.md](../FEATURE_PARITY.md#permanent-native-capability-requirement).
- **Depends on.** M01, M32.
- **Reuse.** Already adapted from Happier. Next candidates `claudexor/packages/harness-codex/src/app-server-approvals.ts` (504 lines, needs `@claudexor/util`, Port) and `happier/apps/cli/src/backends/codex/appServer/` (46 files, Port selectively).
- **Security.** Codex sandbox enforces access, never prompt text.
- **Accept.** Signed-in live question and cancel on this computer. Resume is accepted in M11.
- **Native behaviour.** Keep the provider's own skills and MCP where supported. Today's read-only settings belong to the first step of the file modification order; each restriction is lifted only when M14 can enforce the replacement.
- **Native writes.** Enabled per provider after M16 and M14 pass, and after workspace enforcement is verified on Windows.

### M05 Claude Code native integration
- **Native capabilities (MVP 1).** The same requirement as M04, for Claude Code.
- **Depends on.** M01, M32.
- **Reuse.** `claudexor/packages/harness-claude/src/access-args.ts` (141 lines, `@claudexor/core`, Port).
- **Security.** Tool list and permission mode enforce access.
- **Accept.** Signed-in live question and cancel. Resume is accepted in M11.
- **Native behaviour.** Today the adapter allows only Read, Glob and Grep and loads no MCP servers. This is the read-only step, not a permanent limit: skills and MCP return as M14 can enforce permission on them.
- **Native writes.** Same condition as M04.

### M06 Antigravity native integration
- **Native capabilities.** The same requirement as M04, for Antigravity, when M06 is built.
- **Depends on.** M01, M32, M14.
- **Reuse.** `claudexor/packages/harness-agy/src` (19 files, Port), `happier/apps/cli/src/backends/agy` (31 files, Port), ACP schema crate if `agy` speaks ACP (not verified).
- **Security.** Read only. Workspace write stays blocked (D-009).
- **Accept.** A live read-only answer, plus a test that a write attempt fails.
- **Release.** MVP 2. Never blocks MVP 1.

### M07 Multiple account management
- **Account policy (MVP 2 rules, MVP 1 data).** MVP 1 stores priority, groups and project or model restrictions, and the person chooses. MVP 2 adds usage thresholds, quota reserves and fallback accounts as recommendations the person confirms (M09, M19).
- **Continuity.** Changing account keeps the Messy Bun conversation. A native session stays with the account that created it (M11, M23, M24).
- **Capacity.** Accept with five Codex and two Claude profiles.
- **MVP 1 profile controls.** Support multiple authorized accounts, priority, groups, and project and model restrictions with manual selection. Keep each native session on its owning account when switching in a shared conversation.
- **Depends on.** M31.
- **Reuse.** Own `src/accounts.rs`. Profile ideas from `claudexor` (Port).
- **Security.** Name and config directory only.
- **Accept.** Two accounts answer in turn without sharing sign-in or history.
- **Account selection.** Manual in MVP 1. Recommendations with confirmation in MVP 2 (M19). Automatic switching disabled until provider terms and technical restrictions are verified and documented. Never used to get around a restriction.

### M08 Model and reasoning controls
- **Effort selection.** Manual in MVP 1. In MVP 2, M19 suggests model and effort from task complexity, risk and what the account can do.
- **Depends on.** The adapter of the provider being completed (M04, M05 or M06), each on its own.
- **Reuse.** Own adapters.
- **Security.** None beyond input validation.
- **Accept.** Judged per provider. For each, the picker offers only what the signed-in account reports. Codex and Claude do not wait for Antigravity.
- **Release.** Manual in MVP 1. Adaptive selection is M19, MVP 2.

### M09 Quota and usage management
- **Feeds account policy.** Reported usage and reset times are the input to thresholds and reserves. A value the provider does not report is unknown, never estimated.
- **Depends on.** M07, M31.
- **Reuse.** Use the native Codex App Server protocol directly. Happier demonstrates RPC compatibility and event handling. Claudexor demonstrates separation by account home and observation failures. The Claude reference remains Agent Deck.
- **Security.** Provider runtimes handle their own sign-in. Missing or unavailable measurements show as unknown.
- **Accept.** Numbers match the provider's own screen for a live account.
- **Release.** MVP 2.

### M13 Native tools, skills and MCP
- **Release split.** Preserving existing Codex and Claude Code capability is MVP 1 (M04, M05). Listing, enabling and managing it is MVP 2 (this module).
- **Depends on.** M14, M04, M05.
- **Reuse.** Providers run their own tools and skills; the app lists and toggles them. `opencode/packages/core/src/mcp` (13 files, Effect based, Port ideas only).
- **Security.** Tool results are untrusted. New servers need approval.
- **Accept.** A live MCP tool call appears in the chat with its approval.
- **Release.** MVP 2 adds listing, enabling and approval screens. MVP 1 does not disable what a provider already does, within the active permission mode.

### M14 Permission and approval engine
- **Depends on.** M01, M31.
- **Reuse.** Claudexor approval files above (Port); Happier `permissionModePolicy.ts`, already adapted.
- **Security.** Enforced in Rust at the execution boundary. Deny on error.
- **Accept.** A hostile prompt cannot write or run without an approval.
- **Command and test execution (MVP 1).** Shows the command, working folder, live output and exit status, and can cancel. Uses M01 for the process.
- **Scoped authorization.** The person can allow routine commands for one project. A rule matches the program and its arguments as a list, never a text prefix; chained or redirected commands ask again. Effects on external systems, databases, installed software, network services or files outside the workspace always need their own authorization.
- **Order.** Follows M16. Native writes stay off until both pass.
