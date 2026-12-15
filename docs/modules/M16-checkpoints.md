# M16 Local version history

Release: MVP 1, milestone 3. Status is in [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md).

## Done
- A private Git directory per folder under the app data folder. Works with or without Git in the folder, and needs Git installed (M32).
- Save by name, automatic save before Keep, list, see changed files, restore chosen files or all. The current state is saved before every restore.
- The person's staging area, history, hooks and filters are not used. Bytes are kept exactly. Their repository is only asked, without writing, which ignored files it tracks, so those are covered too.
- One snapshot at a time, each process with its own index, so two saves cannot mix and a run that died cannot block the next one.

## Not covered, and listed to the person
Files that look secret by name, files over 10 MB, links and junctions, other Git repositories inside the folder. Files ignored by `.gitignore` and not tracked by the person's Git are left out without being listed. A restore never overwrites a file that history does not hold.

## Limits
- Not a security boundary. It cannot undo anything outside the folder.
- Secrets are judged by file name only.
- Refused for a drive root, the home folder or a folder holding the app's data. 50,000 files at most.
- Old checkpoints are never removed. shortcut: add pruning when the store size matters.
- A failed automatic save does not block Keep, because Undo still works. Native writes must fail closed instead.

## Tests
`tests/checkpoints.rs`: folder without Git, repository with staged, unstaged and untracked work (index byte for byte unchanged), excluded files, chosen files, junction, file and folder swapped, rename by letter case only, saves at the same moment, lock left by a dead run, tracked file matching an ignore rule, locked and read only files. Screen check of the history dialog with a mocked backend.

## Qualification, 2026-12-15
Passed on Windows with real Git. Four faults found and fixed: a restore left out a file that had become a folder, a rename by letter case only ended with the file removed and the old one not put back, two saves at once failed on a shared index, and a tracked file matching an ignore rule was never saved. A save that cannot read a file fails, so work that requires a checkpoint must not start. Not covered: power loss during a restore (the state before it is in the `Before restore` checkpoint).

## Remaining
Line by line difference view. Try inside the built app on a real project.

## Reuse
Method (private Git directory, capture, restore) follows opencode `packages/core/src/snapshot.ts`. No source copied.
