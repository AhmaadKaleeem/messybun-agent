# M16 Local version history

Release: MVP 1, milestone 3. [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md) gives the status.

## Done
- Each folder has a private Git directory under the app data folder. It works with or without Git in the folder. It needs Git installed (M32).
- The person can save by name. The app also saves automatically before Keep. The person can list saves, see changed files, and restore chosen files or all files. The app saves the current state before every restore.
- The app does not use the staging area, the history, the hooks or the filters of the person. It keeps bytes exactly. It only asks the repository of the person, without writing, which ignored files it tracks. This way those files are covered too.
- One snapshot runs at a time. Each process has its own index. Two saves cannot mix. A run that died cannot block the next run.
- The app can delete the history of a folder without touching the folder (`checkpoints::forget`). M03 uses this.

## Not covered, and listed for the person
- Files that look secret by name.
- Files over 10 MB.
- Links and junctions.
- Other Git repositories inside the folder.

The app leaves out files that `.gitignore` ignores and the Git of the person does not track. It does not list them. A restore never overwrites a file that the history does not hold.

## Limits
- It is not a security boundary. It cannot undo anything outside the folder.
- It judges secrets by file name only.
- It refuses a drive root, the home folder and a folder that holds the data of the app. The limit is 50,000 files.
- The app never removes old checkpoints. shortcut: no pruning, add it when the store size matters.
- A failed automatic save does not block Keep, because Undo still works. Native writes must fail closed instead.

## Tests
`tests/checkpoints.rs` covers these cases.
- A folder without Git.
- A repository with staged, unstaged and untracked work. The index stays the same byte for byte.
- Excluded files and chosen files.
- A junction.
- A file and a folder that swap.
- A rename by letter case only.
- Saves at the same moment.
- A lock that a dead run left.
- A tracked file that matches an ignore rule.
- Locked files and read-only files.
- Deletion of the history of a folder.

The history dialog ran with a mocked backend.

## Qualification, 2026-12-15
It passed on Windows with real Git. The tests found four faults. All four are fixed.
- A restore left out a file that had become a folder.
- A rename by letter case only ended with the file removed and the old file not put back.
- Two saves at the same time failed on a shared index.
- A tracked file that matched an ignore rule was never saved.

A save that cannot read a file fails. Work that needs a checkpoint must not start in that case. Not covered: power loss during a restore. The state before the restore is in the `Before restore` checkpoint.

## Review
`Checkpoints::review` lists what changed since a checkpoint, with the text on both sides. [M15](M15-review.md) uses it.

## Remaining
- A test inside the built app on a real project.

## Reuse
The method (private Git directory, capture, restore) follows opencode `packages/core/src/snapshot.ts`. No source was copied.
