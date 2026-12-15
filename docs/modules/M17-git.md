# M17 Git and GitHub integration

Release: MVP 1. [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md) gives the status.

## This slice: offline commits that the person starts
The Commits view of an opened project does these things.
- Shows what changed.
- Commits the files that the person ticks.
- Lists earlier commits.
- Shows the difference in one file.
- Puts one file back to its state in a commit.

A folder that Git does not track yet can start with `git init`. No provider can reach any of this. Nothing contacts a remote.

## Rules
- The installed `git` does the work. The app gives it a list of arguments and uses no shell.
- Only the ticked files are committed. Other staged and unstaged work stays as it was. This holds when the commit is refused.
- The commit hooks of the project run, as in any Git program. The view says so when there are hooks.
- The app saves a checkpoint before it puts a file back. If a checkpoint cannot cover a file, the app leaves that file alone.
- The app refuses a folder inside a larger repository. This stops a commit of anything outside the opened folder.
- Inherited `GIT_DIR` and similar settings stop the action.

## Verification
`tests/git.rs` uses real Git. It covers a selective commit, a refused hook, putting a file back, a larger repository and a commit name that looks like an option.

## Not in this slice
Branches, merge and conflict review, stash, tags, worktrees, undo of a commit, remotes, push and pull requests.
