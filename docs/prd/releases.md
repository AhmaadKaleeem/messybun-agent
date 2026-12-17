# Releases

[Product definition](../PRD.md)

**MVP 1 makes Messy Bun a daily development environment. MVP 2 makes it an intelligent multi-agent one.** MVP 1 works without any MVP 2 feature.

## Roadmap

There is no release yet. You can run Messy Bun from source. See the [README](../../README.md).

| Version | Ships when | Includes |
|---|---|---|
| v0.1.0 | Every MVP 1 row passes | The first Windows installer, Claude Code and Codex, several accounts per provider, switching in one chat, trust levels and approvals, restore points, local Git, plugins and connectors |
| v0.10.0 | Every MVP 2 row passes | Antigravity, routing and planning, parallel agents and verification, remote access, notifications |
| v1.0.0 | Every module is accepted and the bugs found in v0.10.0 are fixed | The same scope as v0.10.0, with a stable promise |

A module is accepted when the maintainer checks it against its criteria. No module is accepted yet. Evidence for each capability is in [implementation status](../IMPLEMENTATION_STATUS.md).

### What blocks v0.1.0

The [plan for v0.1.0](v0.1.0-plan.md) gives the gaps per module and the order.

- Terminal and file explorer (M18).
- Attachments (M12).
- Account priority, groups and restrictions (M07).
- A live run of the review panel with a signed-in account, and with Codex (M15).
- The rest of local Git (M17), such as branches, stash, merge and remotes.
- A live check of switching between two accounts (M24).
- The installer, checked on a clean Windows computer (M30 is pulled forward).

| Capability | MVP 1 | MVP 2 |
|---|---|---|
| Codex and Claude Code | Required | Extended |
| Antigravity | Not a blocker | Read-only integration |
| Multiple accounts | Manual selection | Recommendations with confirmation |
| Model and reasoning controls | Manual | Adaptive |
| Quota visibility | Deferred | Required where supported |
| Skills and MCP | Native capabilities preserved | Dedicated management |
| Persistent conversations | One Messy Bun conversation across manually selected providers and authorized accounts | Optional conversation and worktree branching |
| Native session resume | Account-bound session handles and incremental handoff context | Advanced context selection and automated handoffs |
| Command and test execution | Required | Orchestrated |
| Checkpoints and restoration | Required | Extended |
| Native file modifications | After safety qualification | Extended |
| Local Git | Full offline local workflow with optional, explicitly authorized publishing | Task-linked Git provenance and workflow integration |
| IDE-style workspace | Required | Extended |
| Basic project memory | Required | Context-aware retrieval |
| Crash recovery | Required | Durable workflow recovery |
| Multi-agent orchestration | Deferred | Required |
| Remote phone access | Deferred | Required |
| Windows installer | Required for v0.1.0 | Extended |
