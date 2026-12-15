# M17 Git and GitHub integration

Release: MVP 1. Status is in [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md).

## This slice: offline commits, started by the person
A Commits view on the opened project shows what changed, commits the files the person ticks, lists earlier commits, shows the difference in a file and puts one file back to how it was in a commit. A folder that is not tracked yet can be started with `git init`.

No provider can reach any of this. Nothing contacts a remote.

## Rules
- The installed `git` does the work, with a list of arguments and no shell.
- Only the ticked files are committed. Other staged and unstaged work stays as it was, also when the commit is refused.
- The project's own commit hooks run, as in any Git program. The view says so when there are any.
- A checkpoint is saved before a file is put back. A file the checkpoint cannot cover is left alone.
- A folder inside a larger repository is refused, so nothing outside the opened folder is committed.
- Inherited `GIT_DIR` and similar settings stop the action.

## Verification
`tests/git.rs` with real Git: selective commit, refused hook, putting a file back, larger repository, option-like commit name.

## Not in this slice
Branches, merge and conflict review, stash, tags, worktrees, undo of a commit, remotes, push and pull requests.
