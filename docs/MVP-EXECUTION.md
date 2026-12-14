# Messy Bun MVP execution

This is a practical reading of the owner-approved [PRD](PRD.md) and [module order](MODULE_DEPENDENCIES.md). It records a recommended execution sequence for the current work.

## The product

Messy Bun is a local Windows workspace for using native Codex and Claude Code on real projects. The person picks the provider, account, model and effort. Messy Bun keeps the project and native session connected, streams work, gives the person control over actions, and preserves a way back when files change.

## MVP 1 from the user's seat

Open a real project and start one conversation with Claude Code. Ask it to investigate a bug. Switch to Codex in that same conversation to implement the fix, then approve and run the project tests. Return to Claude for review without repeating the task. Verify Claude resumes its own session with the relevant intervening evidence. Inspect the diff, exercise selected restore, make a local Git commit, and reopen the same conversation. If the app closes mid-run, reconcile its state without automatic replay.

Use Fixious or Todow for the release walkthrough, in a disposable branch or worktree. Verify each native session stays with its account, permissions are enforced anew, and the local Git flow works without a remote or network. Also check the approved release scope for project instructions and accounts, attachments, terminal and file explorer, Settings, and the Git and GitHub operations. One successful walkthrough is a release gate, alongside the remaining [PRD requirements](PRD.md#requirements).

## Where we are

- M01 runs and stops both providers on Windows. Desktop Codex Stop was observed and Claude Stop was confirmed by the owner.
- Read-only conversations, saved projects and history are usable. Rust now selects the prior session for the same provider and account and projects intervening turns. Policy-aware environment switching, structured evidence and the live round trip remain open.
- M17 has a first offline slice: selective commits, history, differences and putting one file back, tested with real Git.
- The live Claude → Codex → Claude check passed its first turn on 2026-12-15, then stopped because the Codex workspace had no credits.
- M16 checkpoints and M15 proposed changes have fixture evidence. The built desktop flow still needs a live Keep, review and restore check.
- M14 has approval ledger groundwork. A background Git diagnostic does not prove that project commands or provider requests are safely authorized.
- M09 basic usage can be shown when the provider reports it. Codex has an App Server adapter and fixture coverage. Comparing it to the same live profile in Codex remains open. Full quota management is scheduled for MVP 2.

## Work in order

1. **Prove continuity and restore.** Verify Claude → Codex → Claude in one desktop conversation, including a reopen and account-bound resume with incremental context. Close the app during a live turn and verify the run is recorded without replay. Keep then restore a small change and check that existing staged work stays untouched.
2. **Build one real M14 approval flow.** Use an actual project test command under verified workspace enforcement. Show the command and project, require an explicit decision, stream output, report the exit result, and prove Deny and Stop. Cover replay and restart. Extend the same enforced boundary to supported provider approvals and exact project-scoped rules.
3. **Complete the development loop.** Qualify native edits on Windows only after the checkpoint and approval gates pass. Finish review, the required Git operations, and remaining desktop capabilities. Walk through the complete release on a real project.

## MVP 2

The app gains task planning, provider recommendations, parallel worktrees, cross-provider handoffs, independent verification, and remote continuation. Antigravity reading, full quota management, skills and MCP management, and the installer are also in MVP 2. The product's orchestration is a separate deliverable.
