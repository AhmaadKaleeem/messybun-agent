# Decision register

| ID | Decision | State |
|---|---|---|
| D-001 | Happier as application foundation | Superseded |
| D-002 | Independent Messy Bun product | Accepted |
| D-003 | Rust compulsory for the core | Accepted |
| D-004 | Supporting languages permitted | Accepted |
| D-005 | Codex, Claude and Antigravity as peers | Accepted |
| D-006 | Reuse first | Accepted |
| D-007 | Preserve the 20 reference repositories | Accepted |
| D-008 | Preserve the Happier prototype | Accepted |
| D-009 | Antigravity workspace-write blocked | Accepted |
| D-010 | Supplied logo and four brand colors | Accepted |
| D-011 | Impeccable and Taste Skill guidance | Accepted |
| D-012 | SQLite local-first persistence | Proposed |
| D-013 | Axum remote API | Proposed |
| D-014 | Three operating modes | Accepted |
| D-015 | ML routing deferred | Accepted |
| D-016 | IBM Plex Sans and JetBrains Mono | Proposed |
| D-017 | Dark and light tokens in DESIGN.md | Proposed |
| D-018 | Logo background removal | Accepted (user, 2026-12-14) |
| D-019 | Status shown as plain text, no dots (from Fixious) | Proposed |
| D-020 | Session view layout: accounts as tracks, tasks as clips | Rejected by owner, 2026-12-14 |
| D-021 | Night Review layout (chat plus change review panel); providers stay read-only, the app writes a change only after the user keeps it | Approved 2026-12-14, layout reopened by owner the same day; write path proposed |
| D-022 | Unified coding workspace with intelligent orchestration, delivered as MVP 1 then MVP 2 (see PRD.md) | Accepted, 2026-12-14 |
| D-023 | Antigravity, quota visibility and skills and MCP management move after MVP 1; native provider skills and MCP are not artificially disabled | Accepted, 2026-12-14 |
| D-024 | File modification order: read only, proposed changes, checkpoints, permissions, native writes, review and recovery | Accepted, 2026-12-14 |
| D-025 | Automatic checkpoints and real Git commits, kept separate; neither is a security boundary | Accepted, 2026-12-14 |
| D-026 | Accounts: manual in MVP 1, recommendations with confirmation in MVP 2, automatic switching disabled until terms and restrictions are verified | Accepted, 2026-12-14 |
| D-027 | Approved command and test execution with scoped authorization in MVP 1 | Accepted, 2026-12-14 |
| D-028 | Foundational crash recovery in MVP 1; never resend or repeat an uncertain operation | Accepted, 2026-12-14 |
| D-029 | Remote phone access is in the internal alpha (MVP 2); basic project memory is in MVP 1 | Accepted, 2026-12-14 |
| D-030 | Messy Bun owns conversations and execution continuity. Manual provider and eligible account handoffs with incremental context are MVP 1. Deterministic Rust coordinates native sessions. Automated routing, account policy evaluation and delegation remain MVP 2. | Accepted, 2026-12-15 |
| D-031 | Local Git works offline without a remote. GitHub publishing is optional and explicit. Checkpoints are separate from commits and support non-Git projects. Optional task-linked Git provenance is MVP 2. | Accepted, 2026-12-15 |
| D-030 | Full IDE-style workbench with progressive panels and a Settings page; not a full editor | Direction accepted, 2026-12-14; screens not approved |
| D-033 | Claude Code may change files itself only when the person chooses it, after a checkpoint, with no tool that runs programs and with secret files denied. Codex follows after live testing | In use, tested 2026-12-15, owner to confirm |
| D-032 | Commands the person approves run only inside Codex's Windows sandbox in elevated mode, after a checkpoint. The unelevated mode is rejected because it does not block the network. Without elevated mode commands are refused, never run unprotected | In use, tested 2026-12-15, owner to confirm |
| D-034 | A folder stays read-only until the person trusts it. A trusted folder loads their own provider setup and asks before actions. A saved rule covers one folder, one provider and one exact action | Accepted, 2026-12-17 |
| D-035 | A trusted folder has one of three levels: asks for approval, asks when needed, never asks. Never asks removes approvals and the sandbox, after its own confirmation | Accepted, 2026-12-17 |
