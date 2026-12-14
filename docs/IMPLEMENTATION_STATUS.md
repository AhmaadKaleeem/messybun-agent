# Implementation status

Statuses: Planned, Implemented, Fixture-tested, Live-qualified, Accepted, Blocked. Last updated 2026-12-15. MVP 1 scope was approved 2026-12-14 ([PRD.md](PRD.md)). M01 is live-qualified on Windows. The foundation milestone is in progress.

| Capability | Status | Evidence and limits |
|---|---|---|
| M01 process supervision | Live-qualified (Claude Code and Codex) | 11 real-process tests on Windows 11, including isolation between concurrent runs. Signed-in live Stop passed for both adapters. [Spec](modules/M01-core.md). |
| M32 runtime discovery | Fixture-tested | `tests/discovery.rs`. Live adapter checks found Claude Code and Codex 0.177.4 through the npm shim. [Spec](modules/M32-discovery.md). |
| M03 projects | Fixture-tested | `tests/store.rs`. Saved folders, per folder instructions, follow-up guard. [Spec](modules/M03-projects.md). |
| M16 version history | Fixture-tested with real Git | Save, compare, restore. Not tried inside the built app. [Spec](modules/M16-checkpoints.md). |
| M07 accounts | Fixture-tested | Add, rename, remove, check. Two live accounts not tried. [Spec](modules/M07-accounts.md). |
| M25a basic project memory | Fixture-tested | Project Instructions box. [Spec](modules/M25a-memory.md). |
| M11, M23 and M24 conversation continuity | Fixture-tested; live round trip blocked | Account-bound native handles, incremental turns, explicit project notes, file receipts and provider command exit outcomes are stored and projected. 2026-12-15 `tests/live_continuity.rs`: the Claude turn passed, the Codex turn was refused because the workspace is out of credits. File revisions, test results and the desktop walkthrough remain open. [M24 spec](modules/M24-handoffs.md). |
| M10 steps on each turn | Fixture-tested | Files read, searches, commands. A live Claude file read was reported. [Spec](modules/M10-conversations.md). |
| Codex read-only turn, model and effort | Live-qualified for default-model turn and Stop | `tests/live_codex_stop.rs` verified a streamed reply and live cancellation on 2026-12-15. Explicit model and effort parameters remain fixture-tested in `tests/codex_readiness.rs`. |
| Codex model list per account | Live-qualified in core | `tests/live_codex.rs` 2026-12-15: Codex 0.177.4 from npm, 9 models with effort levels. |
| Install a missing provider tool | Implemented | Accounts asks first, then runs the official winget package in a visible window. Screen checked with a mocked backend; a real install through the button not run. [Spec](modules/M32-discovery.md). |
| Claude Code read-only run | Live-qualified in core; model and effort passed model only | `tests/claude_stream.rs`, `tests/live_claude.rs` (2026-12-14: question, resume, stop, model haiku). Not yet checked in the app window. |
| Account profiles (Codex, Claude) | Fixture-tested | `tests/accounts.rs`. Two signed-in accounts never verified live. |
| In-app sign in | Fixture-tested; Codex page reached live | No command window. Claude uses `claude auth login`. `tests/sign_in.rs`, `tests/live_sign_in.rs`. A sign in has not been completed through it. [Spec](modules/M07-accounts.md). |
| Cancel a run | Verified in desktop | Live adapter tests passed with both providers. Codex Stop was observed in native Tauri and its processes exited. The owner confirmed Claude Code Stop in the app. |
| M14 permissions and approvals | In progress | The prototype exercised the approval ledger. Codex read-only explicitly refuses escalation. Allow-once project execution, scope rules and workspace enforcement still need qualification. [Spec](modules/M14-permissions.md). |
| Chats, follow-ups, search | Implemented | `src/tasks.check.ts`. The renderer keeps a conversation ID across provider choices, and the core constructs bounded context from stored records. |
| M31 storage and M26 recovery foundation | Fixture-tested | `tests/store.rs`. Runs recorded before start, cut off runs marked, old WebView chats imported once. The built app starts and creates the database. Kill during a live turn not checked. [Spec](modules/M31-storage.md). |
| Proposed changes: review, keep, undo | Fixture-tested | `tests/edits.rs`, `desktop/src/edits.check.ts`. Providers stay read-only; the app writes after the user presses Keep. Not tried with a live model, so whether models follow the block format is unknown. |
| Workspace UI (The Page) | Implemented | Rebuilt 2026-12-14 to the owner's chosen mockup `.impeccable/mocks/round2/1.png`. Screenshots 1440, 1280 and 430 with a mocked backend in `.impeccable/review/g-*.png`. Interaction guard passes in full, composer 91px at 430 wide (target under 135). The new title bar buttons and window dragging are not yet checked by hand in the Tauri window. |
| Antigravity | Planned | Workspace-write stays blocked. |
| Account limits and models (M09 part) | Claude live-qualified in core, Codex usage fixture-tested | Claude CLI reported plan, four models and two windows. The Codex App Server adapter reads account usage without starting a model turn. The live comparison for Codex remains open. [Spec](modules/M09-quota.md). |
| M17 offline commits | Fixture-tested with real Git | `tests/git.rs`: only ticked files committed, refused hook leaves staging alone, one file put back, larger repository refused. Commits view screenshots with a mocked backend; not yet used in the app window. Branches, merge review, stash, remotes and GitHub not built. [Spec](modules/M17-git.md). |
| Terminal, workflows, routing, remote access | Planned | See `docs/FEATURE_PARITY.md`. |

## Known limits
- Read-only is enforced by Codex's sandbox and by Claude's restricted tool list. Neither was tested with a hostile prompt.
- Changes are exact-text replacements; no delete or rename of files.
- Claude limits are live-qualified in core. Codex usage is fixture-tested and needs a live desktop check. Missing values show as unknown.

## Next task
Rerun `tests/live_continuity.rs` when the Codex workspace has credits, then walk it in the desktop app. M14 needs the owner's choice of execution boundary for project commands before a real test command can run. Native writes stay off until then. M07 still needs a second live account check.

## Open failure
None. The narrow composer target (under 135px at 430 wide) is met at 91px, assertion unchanged.
