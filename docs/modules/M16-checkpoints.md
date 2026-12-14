# M16 Local version history

Status: **fixture-tested with real Git.** MVP 1, milestone 3. Built 2026-12-14.

## Done
- A private Git directory per folder under the app data folder. Works with or without Git in the folder, and needs Git installed (M32).
- Save by name, automatic save before Keep, list, see changed files, restore chosen files or all. The current state is saved before every restore.
- The person's staging area, history, config, hooks and filters are not used. Bytes are kept exactly.

## Not covered, and listed to the person
Files that look secret by name, files over 10 MB, links and junctions, other Git repositories inside the folder. Files ignored by `.gitignore` are left out without being listed. A restore never overwrites a file that history does not hold.

## Limits
- Not a security boundary. It cannot undo anything outside the folder.
- Secrets are judged by file name only.
- Refused for a drive root, the home folder or a folder holding the app's data. 50,000 files at most.
- Old checkpoints are never removed. shortcut: add pruning when the store size matters.
- A failed automatic save does not block Keep, because Undo still works. M14 and native writes must fail closed instead.

## Tests
`tests/checkpoints.rs`: folder without Git, repository with staged, unstaged and untracked work (index byte for byte unchanged), excluded files, chosen files, junction. Screen check of the history dialog with a mocked backend.

The Windows real-Git regression verifies that a single file with both staged and unstaged changes is restored to its working copy while the staged blob, index bytes, HEAD, and Git status are preserved. This qualifies the checkpoint engine for the tested case. Desktop review and restoration acceptance is pending.

## Remaining
Line by line difference view. Try inside the built app on a real project.

## Reuse
Method (private Git directory, capture, restore) follows opencode `packages/core/src/snapshot.ts`. No source copied.
