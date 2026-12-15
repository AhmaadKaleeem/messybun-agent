# Messy Bun MVP execution

This is a practical reading of the owner-approved [PRD](PRD.md) and [module order](MODULE_DEPENDENCIES.md). It records a recommended execution sequence for the current work.

## The product

Messy Bun is a local Windows workspace for using native Codex and Claude Code on real projects. The person picks the provider, account, model and effort. Messy Bun keeps the project and native session connected, streams work, gives the person control over actions, and preserves a way back when files change.

## MVP 1 from the user's seat

Open a real project and start one conversation with Claude Code. Ask it to investigate a bug. Switch to Codex in that same conversation to implement the fix, then approve and run the project tests. Return to Claude for review without repeating the task. Verify Claude resumes its own session with the relevant intervening evidence. Inspect the diff, exercise selected restore, make a local Git commit, and reopen the same conversation. If the app closes mid-run, reconcile its state without automatic replay.

Use Fixious or Todow for the release walkthrough, in a disposable branch or worktree. Verify each native session stays with its account, permissions are enforced anew, and the local Git flow works without a remote or network. Also check the approved release scope for project instructions and accounts, attachments, terminal and file explorer, Settings, and the Git and GitHub operations. One successful walkthrough is a release gate, alongside the remaining [PRD requirements](PRD.md#requirements).

## Current priorities

Set by the owner on 2026-12-15. Status of each is in [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md).

1. Checkpoint and restore qualification.
2. M14 permissions and approved command execution.
3. Safe native workspace edits.
4. Live continuity across providers.
5. Complete local Git.
6. Terminal, file explorer, attachments and Settings.
7. Full MVP 1 end to end acceptance.

Work that does not need the owner continues while sign in or a hands on check is waiting.

## MVP 2

The app gains task planning, provider recommendations, parallel worktrees, cross-provider handoffs, independent verification, and remote continuation. Antigravity reading, full quota management, skills and MCP management, and the installer are also in MVP 2. The product's orchestration is a separate deliverable.
