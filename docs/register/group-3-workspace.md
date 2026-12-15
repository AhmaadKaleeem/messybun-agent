# Group 3. Development workspace

[Module register](../MODULES.md). How to read an entry: **Now** is current status. **Reuse** names candidate files, their main dependencies and the method. **Accept** is the test that closes the module. Methods are Dependency, Copy, Extract, Bridge, Port and New.

### M10 Unified conversations
- **Accept.** Claude → Codex → Claude stays in one visible conversation across restart. See [M24](../modules/M24-handoffs.md).
- **Depends on.** M31 and at least one of M04 or M05.
- **Reuse.** Own `markdown.ts`. Happier `ui/sources/components/tools` renderers (React Native, Port).
- **Security.** No HTML, no clickable untrusted links.
- **Accept.** A live run shows files read and commands run.

### M12 File and image attachments
- **Depends on.** M10, M04, M05.
- **Reuse.** `cezar/packages/web/src/components/composer/composer-attachments.ts` (Copy candidate, imports not checked).
- **Security.** Size limits; only files the person chose.
- **Accept.** An attached image is described correctly in a live run.

### M15 File changes and diff review
- **Depends on.** M14, M16.
- **Reuse.** Own `src/edits.rs`. `claudexor/packages/core/src/diff.ts` (367 lines, no external imports, Port). A diff viewer library for screens (Dependency, to be chosen).
- **Security.** Writes only inside the project, only after approval.
- **Accept.** A live agent change is reviewed, kept and reverted.
- **Order.** Proposed changes with Keep and Undo exist now (step 2). Review of native writes is step 6, after M14.

### M16 Local version history (automatic and manual checkpoints)
- **Native modifications.** A checkpoint is saved automatically before any native agent modification, with or without Git in the folder, and separately from the person's Git. If it cannot be saved, the modification does not start.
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
- **Offline first.** Every local operation works without GitHub or a network. Publishing is optional and asked for each time.
- **Provenance (MVP 2).** Associate commits with tasks, agents, decisions and verification evidence (with M22 and M25).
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
- **Depends on.** M01, M03.
- **Reuse.** `portable-pty` crate and `xterm.js` (Dependency). `happier/apps/cli/src/daemon/terminalPty/terminalPtySessionManager.ts` (436 lines, Port).
- **Security.** The person's terminal is never fed by an agent without approval.
- **Accept.** An interactive program runs in the panel on Windows and dies with it.
