# Requirements

[Product definition](../PRD.md). Order of file modification is in the product definition.

| ID | Requirement | Release |
|---|---|---|
| FR-01 | Open, create and switch projects; per-project instructions; folder environments. Basic worktrees come with local Git (FR-09); parallel worktree management is MVP 2 | MVP 1 |
| FR-02 | Codex and Claude Code through native interfaces: streaming, tools, approvals, cancel, manual model and effort. Existing skills, plugins, MCP servers, hooks, custom agents, commands, project instructions and provider features are kept wherever safely supported | MVP 1 |
| FR-03 | Several account profiles per provider with separate sign-in and session affinity, chosen by the person | MVP 1 |
| FR-04 | Manual mode | MVP 1 |
| FR-04b | Auto and Orchestrated modes | MVP 2 |
| FR-05 | Deterministic, explainable choice of provider, account, model and effort from task complexity, risk and capability. Account priorities, usage thresholds, fallback accounts, quota reserves and project restrictions. Recommendations the person confirms | MVP 2 |
| FR-06 | One conversation across manual provider and account changes, with native sessions bound to their account. Context is built from real file changes, command results, test evidence, confirmed decisions and unresolved requirements. Basic and incremental in MVP 1, advanced selection and orchestration in MVP 2 | MVP 1 and 2 |
| FR-07 | Parallel tasks (at least 3), dependencies, worktree isolation, independent verification | MVP 2 |
| FR-08 | Persistent app conversations with multiple native sessions, including account, environment, model, reasoning effort, effective permissions, execution state and synchronization markers | MVP 1 |
| FR-09 | Offline Git initialization, status, diffs, staging, commits, history, selected restore, revert, branches, stash, merge and conflicts, tags and worktrees. Optional, explicit GitHub publishing | MVP 1 |
| FR-10 | Secure, revocable remote control from a phone: pairing, live streaming, approvals, task control, provider switching, change review, session continuity and notifications | MVP 2 |
| FR-11 | Mark interrupted or uncertain runs; inspect, resume or retry; never resend on its own | MVP 1 |
| FR-11b | Durable workflow recovery | MVP 2 |
| FR-12 | Learning from verified outcomes | After MVP 2 |
| FR-13 | Antigravity read only; quota visibility; skills and MCP management | MVP 2 |
| FR-14 | Approved command and test execution: command, working folder, output, exit status, cancel, permission check, scoped authorization for routine commands | MVP 1 |
| FR-15 | Automatic and manual checkpoints with verified, selective restoration, independent of the person's Git. One is saved before every native agent modification, and the modification does not start without it | MVP 1 |
| FR-16 | Native workspace modifications, only after the file modification order in the product definition is complete | MVP 1 |
| FR-17 | File and image attachments; terminal and file explorer; Settings page | MVP 1 |
| FR-18 | Basic persistent project memory | MVP 1 |
| FR-19 | Windows installer | MVP 2 |
| FR-20 | Authorized work that continues with the window closed, queued tasks, scheduled workflows and completion notifications. Complex schedules come after MVP 2 | MVP 2 |
| FR-21 | Commits associated with tasks, agents, decisions and verification evidence | MVP 2 |
