# Group 1. Application foundation

[Module register](../MODULES.md). How to read an entry: **Now** is current status. **Reuse** names candidate files, their main dependencies and the method. **Accept** is the test that closes the module. Methods are Dependency, Copy, Extract, Bridge, Port and New.

### M01 Rust core and process supervision
- **Background execution (MVP 2).** An authorized run can continue with the window closed, under the same supervision and limits. Owned with M29 and M28.
- **Purpose.** Start, stream, stop and account for provider processes.
- **Depends on.** Nothing.
- **Reuse.** `agent-client-protocol-schema` crate 1.24.0 (Dependency, where a provider speaks ACP). Own `src/codex.rs` and `src/claude.rs` stay.
- **Security.** No shell string building; arguments passed as a list.
- **Accept.** A cancelled run leaves no child process on Windows.

### M31 Persistent storage
Added to the owner's list, which names it in the foundation group but gives it no number. Most later modules depend on it.
- **Purpose.** SQLite store for projects, sessions, accounts, runs and events.
- **Continuity.** Persist conversation ownership, native session relationships and context frontiers. Support user-defined account policy data and optional links from development tasks to observable evidence, checkpoints and Git history as their modules land.
- **Depends on.** Nothing.
- **Reuse.** `rusqlite` with bundled SQLite (Dependency). Schema ideas from `emdash/apps/emdash-desktop/src/core/services/app-db/node/schema.ts` (Port).
- **Security.** No secrets in any table.
- **Accept.** History and settings survive restart and a schema upgrade; old WebView chats are imported.

### M02 Desktop application shell
- **Settings acceptance.** Every setting shown changes behaviour and survives a restart. Unbuilt sections are not shown.
- **Targets.** WCAG 2.2 AA, startup under 5s and idle memory under 300MB are measured here before release.
- **Purpose.** Window, layout, keyboard, panels.
- **Depends on.** Approved design. Cross-cutting: the layout and shared components come first, and each module adds its own panel.
- **Reuse.** Own screens (M15 review flow stays). Panel and command patterns from Happier and Emdash (Port).
- **Security.** Agent output rendered as text only; Tauri permissions kept minimal.
- **Accept.** Every action works by keyboard at 1440, 1024 and 430, inside the Tauri window.
- **Settings page.** Permissions, runtime configuration, checkpoint preferences, appearance, integrations, privacy and diagnostics. Each section fills in as its module lands.

### M03 Project and environment management
- **Worktrees.** Not needed to accept M03. Basic worktree commands belong to M17, parallel worktrees to M21 (MVP 2).
- **Purpose.** Open, create and switch projects; choose where an agent works (folder or worktree).
- **Depends on.** M31 only.
- **Reuse.** `happier/apps/cli/src/scm/backends/git/operations/worktreeOperations.ts` (Node only, Port). `emdash` `features/projects` (Port). Remote environments stay hidden until M28.
- **Security.** Paths checked in Rust; an agent cannot widen its own folder.
- **Accept.** Switching project never sends a follow-up into the wrong folder.

### M26 Execution recovery
- **Scope.** Foundation only: run states, marking interrupted runs, never re-sending. Workflow recovery is specified inside M20.
- **Continuity.** Reconcile interrupted and uncertain work before another provider takes over. Preserve what is known about execution without implying success or repeating an action.
- **Depends on.** M31, M01.
- **Reuse.** Prototype `workflowJournal.ts` (Port). `cli-agent-orchestrator` session and inbox services (ideas).
- **Security.** Consequential steps are never repeated silently.
- **Accept.** Killing the app mid-run never repeats a write.
- **MVP 1.** Run state is saved as it changes. After a crash a run is marked interrupted, or uncertain when it may have acted. The person can inspect it, resume where the provider supports it (M11) or retry by their own choice. Nothing is resent automatically.
- **MVP 2.** Durable workflow recovery.

### M32 Runtime discovery and sign-in
Split from M30 so that providers do not wait for the installer.
- **Purpose.** Find Codex, Claude Code, Git and later Antigravity, report versions and start each tool's own sign-in.
- **Depends on.** M01.
- **Reuse.** `which` crate (Dependency). Install locations from `happier` and `cezar` login drivers (to be inspected).
- **Security.** Only absolute paths are run. The app never sees credentials.
- **Accept.** A tool installed by each common method is found, or the person is told how to install it.
