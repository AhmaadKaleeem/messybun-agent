# Module register and architecture

Status: **approved in principle by the owner, 2026-12-14, with the corrections applied below.** No module is implemented until the owner approves its specification. This replaces the nine-module map and the R0 to R9 order in `FEATURE_PARITY.md`. Order and dependencies are in [MODULE_DEPENDENCIES.md](MODULE_DEPENDENCIES.md). Specifications are in `modules/` and are written only when a module starts.

## Method (permanent)

Each module goes through specification, reference inspection, technical design, interface design, implementation, verification and acceptance by the owner. A module is a complete vertical slice from storage to screen. Independent modules run in parallel once their contracts are agreed, and nothing is built against a guessed interface. **A test assertion or acceptance criterion is never weakened to make it pass.** A change to one needs the owner's approval.

Reuse is evaluated in this order: dependency, copy, extract, bridge, port, new. Every "Port" below is provisional until the module specification records why extraction and bridging were rejected.

## Releases

Scope is defined in [PRD.md](PRD.md). The register holds 32 IDs: the 30 named by the owner, M31 storage and M32 runtime discovery (split from M30 at the owner's request).

| Release | Modules |
|---|---|
| MVP 1 | M01, M02, M03, M04, M05, M07, M08, M10, M11, M12, M14, M15, M16, M17, M18, M23 (incremental context), M24 (manual handoffs), M25 (basic), M26 (foundation), M31, M32 |
| MVP 2 | M06, M09, M13, M19, M20, M21, M22, M23 (advanced context), M24 (automated handoffs), M25 (retrieval), M26 (workflows), M28, M29 (notifications), M30 |
| After MVP 2 | M27, M29 (scheduled workflows) |

## Words used for status

| Status | Meaning |
|---|---|
| Live | Run against a signed-in provider. See [implementation status](IMPLEMENTATION_STATUS.md) for current evidence. |
| Fixture | Tested in Rust or TypeScript with recorded or fake input |
| Screen | Seen working in a browser with a fake backend |
| Written | Code exists, behaviour not tested |
| None | Not built |

## Baseline from the module register audit

| Check | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --all-targets`, desktop clippy | Pass |
| `cargo test --locked` | Pass (7 tests) |
| `npm run build` and the three `*.check.ts` files | Pass |
| Browser scripts `shoot4`, `r6`, `rename` | No exceptions |
| Browser script `probe` | Runs, but one step looks for an old button label and is skipped |
| Browser script `guard` | **Fails.** See below |
| Claude Code CLI | 2.1.334 present, not signed in |
| Codex and `agy` CLIs | Not on PATH |
| Tauri window | Starts with `cargo run`; no feature verified inside it |
| Installer | Never built |

**Open failure: narrow composer height.** At 430px wide the composer measures 215px. The target in the first version of `guard.mjs` was under 135px. It measured 165px at that time, and the limit was later raised to 175px and then 225px so that the script passed. That hid the failure. The limit is back at 135px and the check fails until the composer is redesigned.

Since that audit the composer was rebuilt and measures 91px at 430px wide, with the 135px limit unchanged.

The browser scripts live in a temporary session folder, not in the repository. Moving them into the repository is part of M30.

## Facts that shape the reuse plan

- **The core engine is Rust by the owner's decision (D-003).** Process control, permissions, routing, session identity, recovery and storage are core, so they use Rust crates, copied Rust or a port. Everything else may keep its language: screens copy React and TypeScript, and helpers may run through a bridge when the specification shows it is safe.
- **Most large implementations are tied to their own app.** Happier and Claudexor files import their internal packages, so extracting them costs more than the file size suggests.
- **Agent Router runs on macOS and Linux only** by its own README, and its runtime, coordinator and feedback crates use `nix`. Its policy and decision crates have no platform dependency but have not been built on Windows.
- **Neither snapshot candidate covers a folder without Git as written.** OpenCode enables snapshots only for Git projects. Agent Deck stores a patch against an existing commit.
- **The earlier prototype holds routing, workflow and handoff code** in `app/apps/cli/src/session/workflows` (about 1,600 lines of TypeScript, tests beside it). It is our own starting point for M19, M20, M22, M24 and M26, ported to Rust.

## Reference revisions and licences

| Repository | Revision | Licence |
|---|---|---|
| happier | 925f6a19 | MIT (`LICENCE`) |
| opencode | e160cfd4 | MIT |
| claudexor | 5d8c39c | MIT |
| agent-deck | 497ce09 | MIT |
| cezar | 25bab84 | MIT |
| happy | 104ff1e | MIT |
| emdash | 5b29944 | Apache-2.0 |
| agent-client-protocol | a58f8cc | Apache-2.0 |
| agent-router | e6aeb17 | Apache-2.0, has NOTICE |
| cli-agent-orchestrator | 5e2a392 | Apache-2.0, has NOTICE |
| orkestra | 68ef18b | Apache-2.0, has NOTICE |
| mem0, graphiti | 50d6f44, 73499b8 | Apache-2.0 |
| RouteLLM | 0b64fda | Apache-2.0 |
| LLMLingua, repomix, serena, claude-orchestrate | 2c6af3f, 597d877, 09b14b9, 0bf2ab7 | MIT |
| impeccable, taste-skill | 06493d7, 952435f | Design guidance only, no product code |

Licences were identified from the top-level files and a sample of nested ones. Before any file is copied, check the headers of that file and record it in `THIRD_PARTY.md` with revision, source files, licence, destination and the test that proves it works.

## How to read a module

**Now** is current status. **Reuse** names candidate files, their main dependencies and the method. Methods are Dependency, Copy, Extract, Bridge, Port and New. Files were located and their imports listed; unless stated, their behaviour was not read or run. **Accept** is the test that closes the module.

---

## Group 1. Application foundation

### M01 Rust core and process supervision
- **Purpose.** Start, stream, stop and account for provider processes.
- **Now.** Live-qualified on Windows 11 with Claude Code and Codex. Independent runs, process-tree cleanup, caller-supplied time limits and process results are covered in the [M01 specification](modules/M01-core.md).
- **Depends on.** Nothing.
- **Reuse.** `agent-client-protocol-schema` crate 1.24.0 (Dependency, where a provider speaks ACP). Own `src/codex.rs` and `src/claude.rs` stay.
- **Security.** No shell string building; arguments passed as a list.
- **Accept.** A cancelled run leaves no child process on Windows.

### M31 Persistent storage
Added to the owner's list, which names it in the foundation group but gives it no number. Most later modules depend on it.
- **Purpose.** SQLite store for projects, sessions, accounts, runs and events.
- **Continuity.** Persist conversation ownership, native session relationships and context frontiers. Support user-defined account policy data and optional links from development tasks to observable evidence, checkpoints and Git history as their modules land.
- **Now.** None. Chats sit in WebView storage, newest 100 only.
- **Depends on.** Nothing.
- **Reuse.** `rusqlite` with bundled SQLite (Dependency). Schema ideas from `emdash/apps/emdash-desktop/src/core/services/app-db/node/schema.ts` (Port).
- **Security.** No secrets in any table.
- **Accept.** History and settings survive restart and a schema upgrade; old WebView chats are imported.

### M02 Desktop application shell
- **Purpose.** Window, layout, keyboard, panels.
- **Now.** Screen. Design direction reopened.
- **Missing.** Panels for history, terminal and agents; settings; checks inside the Tauri window.
- **Depends on.** Approved design. Cross-cutting: the layout and shared components come first, and each module adds its own panel.
- **Reuse.** Own screens (M15 review flow stays). Panel and command patterns from Happier and Emdash (Port).
- **Security.** Agent output rendered as text only; Tauri permissions kept minimal.
- **Accept.** Every action works by keyboard at 1440, 1024 and 430, inside the Tauri window.
- **Settings page.** Permissions, runtime configuration, checkpoint preferences, appearance, integrations, privacy and diagnostics. Each section fills in as its module lands.

### M03 Project and environment management
- **Purpose.** Open, create and switch projects; choose where an agent works (folder or worktree).
- **Now.** Screen. Folder picker with recent folders.
- **Missing.** Saved project list, open or create, per-project instructions. Git status and worktree environments belong to M17.
- **Depends on.** M31 only.
- **Reuse.** `happier/apps/cli/src/scm/backends/git/operations/worktreeOperations.ts` (Node only, Port). `emdash` `features/projects` (Port). Remote environments stay hidden until M28.
- **Security.** Paths checked in Rust; an agent cannot widen its own folder.
- **Accept.** Switching project never sends a follow-up into the wrong folder.

### M26 Execution recovery
- **Scope.** Foundation only: run states, marking interrupted runs, never re-sending. Workflow recovery is specified inside M20.
- **Continuity.** Reconcile interrupted and uncertain work before another provider takes over. Preserve what is known about execution without implying success or repeating an action.
- **Depends on.** M31, M01.
- **Now.** Fixture. An interrupted run is marked stopped and not re-sent.
- **Reuse.** Prototype `workflowJournal.ts` (Port). `cli-agent-orchestrator` session and inbox services (ideas).
- **Security.** Consequential steps are never repeated silently.
- **Accept.** Killing the app mid-run never repeats a write.
- **MVP 1.** Run state is saved as it changes. After a crash a run is marked interrupted, or uncertain when it may have acted. The person can inspect it, resume where the provider supports it (M11) or retry by their own choice. Nothing is resent automatically.
- **MVP 2.** Durable workflow recovery.

### M32 Runtime discovery and sign-in
Split from M30 so that providers do not wait for the installer.
- **Purpose.** Find Codex, Claude Code, Git and later Antigravity, report versions and start each tool's own sign-in.
- **Now.** Fixture. Finds `codex.exe` and `claude.exe` on PATH only.
- **Missing.** `.cmd` and package manager installs, version check, clear guidance when missing.
- **Depends on.** M01.
- **Reuse.** `which` crate (Dependency). Install locations from `happier` and `cezar` login drivers (to be inspected).
- **Security.** Only absolute paths are run. The app never sees credentials.
- **Accept.** A tool installed by each common method is found, or the person is told how to install it.

## Group 2. Native providers and accounts

The [permanent native capability requirement](FEATURE_PARITY.md#permanent-native-capability-requirement) applies to M04, M05, M06, M08, M13 and M32. Discover and reuse existing native configuration where supported. Provider and account isolation and verified activation permissions apply independently to each capability.

### M04 Codex native integration
- **Now.** Fixture. Read-only App Server turn.
- **Missing.** Live run, tool events. Approvals come with M14, images with M12.
- **Depends on.** M01, M32.
- **Reuse.** Already adapted from Happier. Next candidates `claudexor/packages/harness-codex/src/app-server-approvals.ts` (504 lines, needs `@claudexor/util`, Port) and `happier/apps/cli/src/backends/codex/appServer/` (46 files, Port selectively).
- **Security.** Codex sandbox enforces access, never prompt text.
- **Accept.** Signed-in live question and cancel on this computer. Resume is accepted in M11.
- **Native behaviour.** Keep the provider's own skills and MCP where supported. Today's read-only settings belong to the first step of the file modification order; each restriction is lifted only when M14 can enforce the replacement.
- **Native writes.** Enabled per provider after M16 and M14 pass, and after workspace enforcement is verified on Windows.

### M05 Claude Code native integration
- **Now.** Fixture. CLI 2.1.334 accepted the read-only flags.
- **Missing.** Sign-in and live answer, approvals, tool events.
- **Depends on.** M01, M32.
- **Reuse.** `claudexor/packages/harness-claude/src/access-args.ts` (141 lines, `@claudexor/core`, Port).
- **Security.** Tool list and permission mode enforce access.
- **Accept.** Signed-in live question and cancel. Resume is accepted in M11.
- **Native behaviour.** Today the adapter allows only Read, Glob and Grep and loads no MCP servers. This is the read-only step, not a permanent limit: skills and MCP return as M14 can enforce permission on them.
- **Native writes.** Same condition as M04.

### M06 Antigravity native integration
- **Now.** None. `agy` not installed here.
- **Depends on.** M01, M32, M14.
- **Reuse.** `claudexor/packages/harness-agy/src` (19 files, Port), `happier/apps/cli/src/backends/agy` (31 files, Port), ACP schema crate if `agy` speaks ACP (not verified).
- **Security.** Read only. Workspace write stays blocked (D-009).
- **Accept.** A live read-only answer, plus a test that a write attempt fails.
- **Release.** MVP 2. Never blocks MVP 1.

### M07 Multiple account management
- **MVP 1 profile controls.** Support multiple authorized accounts, priority, groups, and project and model restrictions with manual selection. Keep each native session on its owning account when switching in a shared conversation.
- **Now.** Fixture for add, Screen for pick and rename.
- **Missing.** Two signed-in accounts live, remove, health check, session affinity.
- **Depends on.** M31.
- **Reuse.** Own `src/accounts.rs`. Profile ideas from `claudexor` (Port).
- **Security.** Name and config directory only.
- **Accept.** Two accounts answer in turn without sharing sign-in or history.
- **Account selection.** Manual in MVP 1. Recommendations with confirmation in MVP 2 (M19). Automatic switching disabled until provider terms and technical restrictions are verified and documented. Never used to get around a restriction.

### M08 Model and reasoning controls
- **Now.** Fixture. Codex list from `model/list` shape; Claude fixed list.
- **Missing.** Live model discovery, showing only supported efforts.
- **Depends on.** The adapter of the provider being completed (M04, M05 or M06), each on its own.
- **Reuse.** Own adapters.
- **Security.** None beyond input validation.
- **Accept.** Judged per provider. For each, the picker offers only what the signed-in account reports. Codex and Claude do not wait for Antigravity.
- **Release.** Manual in MVP 1. Adaptive selection is M19, MVP 2.

### M09 Quota and usage management
- **Now.** Claude snapshot is live-qualified in core. Codex snapshot is implemented and fixture-tested. Live comparison with the same Codex account is pending.
- **Depends on.** M07, M31.
- **Reuse.** Use the native Codex App Server protocol directly. Happier demonstrates RPC compatibility and event handling. Claudexor demonstrates separation by account home and observation failures. The Claude reference remains Agent Deck.
- **Security.** Provider runtimes handle their own sign-in. Missing or unavailable measurements show as unknown.
- **Accept.** Numbers match the provider's own screen for a live account.
- **Release.** MVP 2.

### M13 Native tools, skills and MCP
- **Now.** None. MCP is switched off for Claude runs.
- **Depends on.** M14, M04, M05.
- **Reuse.** Providers run their own tools and skills; the app lists and toggles them. `opencode/packages/core/src/mcp` (13 files, Effect based, Port ideas only).
- **Security.** Tool results are untrusted. New servers need approval.
- **Accept.** A live MCP tool call appears in the chat with its approval.
- **Release.** MVP 2 adds listing, enabling and approval screens. MVP 1 does not disable what a provider already does, within the active permission mode.

### M14 Permission and approval engine
- **Now.** Fixture for read only only.
- **Missing.** Ask cards, levels, remembered rules, audit trail.
- **Depends on.** M01, M31.
- **Reuse.** Claudexor approval files above (Port); Happier `permissionModePolicy.ts`, already adapted.
- **Security.** Enforced in Rust at the execution boundary. Deny on error.
- **Accept.** A hostile prompt cannot write or run without an approval.
- **Command and test execution (MVP 1).** Shows the command, working folder, live output and exit status, and can cancel. Uses M01 for the process.
- **Scoped authorization.** The person can allow routine commands for one project. A rule matches the program and its arguments as a list, never a text prefix; chained or redirected commands ask again. Effects on external systems, databases, installed software, network services or files outside the workspace always need their own authorization.
- **Order.** Follows M16. Native writes stay off until both pass.

## Group 3. Development workspace

### M10 Unified conversations
- **Now.** Messy Bun owns the conversation. Runs record provider, account, project, model, effort and status in the same transcript. The first incremental resume slice is covered by storage tests.
- **Accept.** Claude → Codex → Claude stays in one visible conversation across restart. See [M24](modules/M24-handoffs.md).
- **Missing.** Step list, tool events, links and richer formatting.
- **Depends on.** M31 and at least one of M04 or M05.
- **Reuse.** Own `markdown.ts`. Happier `ui/sources/components/tools` renderers (React Native, Port).
- **Security.** No HTML, no clickable untrusted links.
- **Accept.** A live run shows files read and commands run.

### M12 File and image attachments
- **Now.** None.
- **Depends on.** M10, M04, M05.
- **Reuse.** `cezar/packages/web/src/components/composer/composer-attachments.ts` (Copy candidate, imports not checked).
- **Security.** Size limits; only files the person chose.
- **Accept.** An attached image is described correctly in a live run.

### M15 File changes and diff review
- **Now.** Fixture. Exact-text edits, keep, undo.
- **Missing.** Selective accept, comments, review of real agent writes, delete and rename.
- **Depends on.** M14, M16.
- **Reuse.** Own `src/edits.rs`. `claudexor/packages/core/src/diff.ts` (367 lines, no external imports, Port). A diff viewer library for screens (Dependency, to be chosen).
- **Security.** Writes only inside the project, only after approval.
- **Accept.** A live agent change is reviewed, kept and reverted.
- **Order.** Proposed changes with Keep and Undo exist now (step 2). Review of native writes is step 6, after M14.

### M16 Local version history (automatic and manual checkpoints)
- **Now.** None.
- **Depends on.** M01, M31, M32.
- **Reuse.** `opencode/packages/core/src/snapshot.ts` (269 lines) with `git.ts` (1,594 lines), both Effect based (Port the method: private Git directory, capture, diff, restore). `agent-deck/internal/git/task_checkpoint.go` (576 lines, Port its safety checks for filters and Git operations in progress). `claudexor/packages/workspace/src/object-revert.ts` (347 lines, Port ideas).
- **Method.** A private store per folder in the app data directory, so it works without Git and never touches the person's staging area or history.
- **Features.** Automatic checkpoint before consequential changes, manual checkpoint, compare, restore selected files, restore all. Restoring saves the current state first.
- **Security.** Secret files and large files are excluded and listed to the person.
- **Accept.** Restore works in a folder with and without Git, and `git status` of the person's repository is unchanged by checkpoints.
- **Order.** Before M14 and before any native write.
- **Qualification.** Restore is proved on a repository with staged, unstaged and untracked work: all of it survives and the staging area is byte for byte unchanged.
- **Limit.** Not a security boundary. It cannot undo what a command does outside the folder.

### M17 Git and GitHub integration
- **Now.** None.
- **Depends on.** M16, M03, M14, M32.
- **Features.** Offline init, status, staging, commits, history, diffs, branches, safe revert and restore, stash, merge and conflict review, tags, and worktrees. Remote setup, push, pull and pull requests require explicit authorization. Checkpoints are independent of Git commits and also work for projects without Git. MVP 2 can link Git commits to tasks, providers, verification and checkpoints.
- **Going back locally.** Every action saves a checkpoint first, so it can itself be undone.

  | The person wants to | Git does | Offered when |
  |---|---|---|
  | Discard changes not yet committed | Restore files; remove new files that were selected | Always, with the list shown first |
  | Undo the last commit and keep the work | `git reset --soft HEAD~1` | The commit is not published |
  | Go back to an earlier commit | Move the branch there, after saving a hidden ref to where it was | Those commits are not published |
  | Cancel one commit's changes | `git revert` | Always, and the only choice once published |
  | Return from any of these | Restore the hidden ref and checkpoint | Always |
- **Reuse.** The installed `git` program (Dependency, owner decision 2026-12-14). Bundling Git is decided with M30; `git2` or `gix` only for a measured need. `emdash` `features/source-control` and `features/github` for screens and flows (evaluate Copy first). `happier/apps/cli/src/scm/backends/git`.
- **Security.** No force push or history rewrite without separate confirmation. Credentials stay with Git's credential manager.
- **Accept.** Commit, discard, undo, go back and recover in a test repository; push refused when not authorized.
- **Release.** MVP 1, including explicit GitHub publishing.

### M18 Terminal and file explorer
- **Now.** None.
- **Depends on.** M01, M03.
- **Reuse.** `portable-pty` crate and `xterm.js` (Dependency). `happier/apps/cli/src/daemon/terminalPty/terminalPtySessionManager.ts` (436 lines, Port).
- **Security.** The person's terminal is never fed by an agent without approval.
- **Accept.** An interactive program runs in the panel on Windows and dies with it.

## Group 4. Orchestration and parallel execution

### M19 Adaptive provider and model routing
- **Policies.** Combine eligible accounts, user priorities and reserves, project and model restrictions, reported quota, and native session affinity. Recommend provider, model, account and reasoning based on task evidence. Keep automatic account switching disabled pending policy verification.
- **Now.** None in this product.
- **Depends on.** M07, M08, M09, M14.
- **Reuse.** Own prototype `routeTask.ts` (124 lines, Port first). `agent-router` `router-policy` and `router-decision` crates (Dependency only if they build on Windows).
- **Security.** Never routes past a permission or to a signed-out account; explains each choice.
- **Accept.** Deterministic tests for every rejection reason.
- **Accounts.** Recommends an account; the person confirms. No automatic switching (see M07).

### M20 Workflow planning and delegation
- **Execution graph.** Persist an editable plan with dependencies and admit each step once. Start with the smallest eligible execution and escalate with authorization when evidence, risk or uncertainty warrants it.
- **Depends on.** M19, M14, M26, M31.
- **Now.** None.
- **Reuse.** Prototype `workflowPlan.ts`, `workflowGraph.ts`, `coordinateStep.ts`, `runAgentWorkflow.ts` (Port). `orkestra/src/orkestra/kernel/scheduler.py` (ideas).
- **Security.** Model plans are proposals. The person authorizes a scope (folder, permissions, providers, limits) once, and is asked again only when a step goes outside it.
- **Accept.** A two-step live task with a visible plan.

### M21 Parallel execution and worktrees
- **Isolation.** Link worktrees and their evidence to the conversation and task. Reconcile the environment before transferring context or integrating changes.
- **Depends on.** M17, M20.
- **Now.** Screen only for several chats running.
- **Reuse.** `cezar/packages/cezar/src/git-worktree.ts` (1,059 lines, Port). `agent-deck/internal/git/worktreeinclude.go` (581 lines, Port).
- **Security.** A worktree is not a sandbox; permissions still apply.
- **Accept.** Two agents change the same file in separate copies and the merge is reviewed.

### M22 Independent verification
- **Evidence.** Require checks appropriate to risk, including observable changes, real build and test results, boundary enforcement and independent review where useful.
- **Depends on.** M20.
- **Now.** None.
- **Reuse.** `orkestra/src/orkestra/verify/runner.py` (246 lines, Port). Prototype `independentOf` rule.
- **Security.** The reviewer cannot edit what it judges.
- **Accept.** A second provider rejects a planted defect.

### M27 Performance-based routing feedback
- **Observations.** Record task category, execution settings, retries, duration, context overhead and verified outcomes when available. Performance-based selection waits until after MVP 2.
- **Depends on.** M19, M22, M31. Deterministic routing comes first (D-015).
- **Now.** None.
- **Reuse.** `agent-router` `router-feedback` ideas; `RouteLLM` for later study.
- **Security.** No prompts or code leave the computer.
- **Accept.** Outcomes are recorded and shown before they influence anything.
- **Release.** After MVP 2.

## Group 5. Context and continuity

### M11 Persistent sessions and resume
- **Now.** Native handles, stored per run, are resolved by conversation, provider, account and permission mode within a pinned project. The returning provider receives intervening evidence.
- **Depends on.** M31, M04, M05.
- **Reuse.** `claudexor/packages/harness-codex/src/continuity.ts` (118) and `harness-claude/src/continuity.ts` (191), Node only, Port. `happy/packages/happy-cli/src/resume/` (Port).
- **Security.** Session identity stays bound to account, environment, and compatible permissions. An account change cannot bypass usage restrictions.
- **Accept.** A live follow-up after restart uses the native session.
- **Release.** MVP 1.

### M23 Context engineering
- **Depends on.** M10, M31.
- **MVP 1.** Current project instructions and bounded incremental conversation and execution evidence indexed by the last confirmed native turn.
- **MVP 2.** Task-aware code and knowledge selection, context inspection and overhead benchmarks. See [M23 spec](modules/M23-context.md).
- **Reuse.** Provider compaction first. `repomix/src/core/packager.ts` (Bridge candidate, decides nothing). `LLMLingua` later.
- **Security.** No credentials or unrelated private files.
- **Accept.** A packed context stays under its budget and lists what it left out.

### M24 Cross-provider handoffs
- **Depends on.** M11, M23.
- **MVP 1.** Manual same-conversation transitions across providers and authorized accounts, including return to the original native session.
- **MVP 2.** Automated handoffs inside authorized workflows.
- **Reuse.** Prototype `contextPacket.ts` (47 lines, Port). `happier/.../claude/handoff/` and `codex/handoff/` (Port).
- **Security.** Handoffs carry no credentials; the person sees the packet.
- **Accept.** Claude investigates, Codex fixes and runs approved tests, Claude resumes its native session and reviews, and the same conversation continues after the app reopens. See [M24 spec](modules/M24-handoffs.md).

### M25 Persistent project memory
- **Depends on.** Basic memory: M31, M03. Retrieval: M23.
- **Now.** Editable project instructions are stored and supplied on each turn. Versioned confirmed knowledge is pending.
- **Reuse.** Provider instruction files and native memory first. `mem0` and `graphiti` need Python and more services; decide later.
- **Security.** Memory is visible, editable and deletable.
- **Accept.** A stated project rule is applied in a new session.
- **Release.** MVP 1 covers editable notes and confirmed decisions, with source and revision where available. Distinguish confirmed decisions, suggestions, observed facts and outdated entries. MVP 2 uses task-aware retrieval and verification dates. See [M25a spec](modules/M25a-memory.md).

## Group 6. Access and operations

### M28 Remote access and phone pairing
- **Depends on.** M31, M14. Part of the original MVP.
- **Now.** None.
- **Reuse.** `happy/packages/happy-cli/src/api/encryption.ts` (247 lines) and the Happier server auth (60 files) for design; Port to Rust with Axum (D-013, proposed).
- **Security.** Authenticated, encrypted, revocable. No unauthenticated daemon.
- **Accept.** A phone approves a change, and a revoked phone is refused.

### M29 Notifications and scheduled tasks
- **Depends on.** M31, M20.
- **Now.** None.
- **Reuse.** `happier/apps/ui/src-tauri/src/desktop_notification.rs` (215 lines, Rust and Tauri, **Copy candidate**). `cezar/packages/cezar/src/automations/scheduler.ts` (469 lines, Port).
- **Security.** Scheduled runs cannot gain permissions the person did not grant.
- **Accept.** A scheduled read-only task runs once and notifies.
- **Release.** Notifications in MVP 2. Complex scheduled workflows are outside the MVP.

### M30 Installer, diagnostics and updates
- **Depends on.** M02, M32.
- **Now.** None for installer and updates. Error messages are Screen.
- **Reuse.** Tauri bundler and updater plugin (Dependency). `happier/apps/ui/src-tauri/src/app_updates/relaunch.rs` (Copy candidate).
- **Security.** Signed updates; diagnostics strip secrets.
- **Accept.** Install on a clean Windows user and update once. Finding tools is accepted in M32.
- **Release.** MVP 2. MVP 1 runs as a locally built app.

---

## Order

Six milestones, in [MODULE_DEPENDENCIES.md](MODULE_DEPENDENCIES.md). Milestones 1 to 3 are MVP 1. M02 runs through all of them.

## Open decisions

1. Approve the M01 specification.
2. Approve the workbench mockups.
3. Before M04 and M05 can be accepted, sign in to Claude Code, and install and sign in to Codex.
4. A licence for Messy Bun itself has not been chosen.
5. Provider terms for using several accounts have not been checked.

## Document conflicts found

| Document | Conflict | Handling |
|---|---|---|
| `DESIGN.md`, decision D-021, status | Say the design is final | Marked reopened |
| `FEATURE_PARITY.md` | "Messy Bun today" column is older than the code, and its release order moves original MVP items to later | Noted at its top; this register wins |
| `PRD.md` | Older MVP and release numbers | Replaced by the approved scope, 2026-12-14 |
| `SYSTEM_DESIGN.md` | Describes only current boundaries | Extend as each module is built |
