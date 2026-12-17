# M15 Review of changes

Release: MVP 1. [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md) gives the status.

## Two kinds of change
- **Proposed changes.** In a folder that is not trusted, the agent proposes exact text replacements. The person keeps or skips each one. Nothing is written until Keep. Keep and Undo already worked before this page.
- **Changes the agent made itself.** In a trusted folder the agent writes with its own tools. The app saves a checkpoint first (M16) and keeps its id with the run. After the run, a review panel lists each file the agent changed.

## The review panel (2026-12-17)
- It lists files as added, removed, changed or renamed. A rename names the old path. A file that moved and changed shows as one removal and one addition.
- A changed text file shows the lines that changed. Unchanged stretches fold away, with three lines kept beside each change. The diff is the shortest list of added and removed lines.
- A file that is not text, or is over 200 KB, is listed without its text. The panel lists at most 200 files and says how many it left off.
- Undo puts one file back from the checkpoint. For a rename, both paths go back together. The app saves the current state first, so an undo can be undone in History.
- The files are already in the folder. The panel has no Keep button, because there is nothing to write.
- The person can comment on an added or removed line. Comments wait in the chat. The next question carries them to the agent with the file, the line number and the line text. The chat shows how many comments went with the question.
- The checkpoint id is stored with the run, so the panel is still there after a restart.

## Limits
- The panel compares the folder with the checkpoint taken before that run. If a later run changed the same file, the panel shows both changes together. An undo goes back to the state before the run.
- A change of line endings only shows as a changed file with no changed lines.
- A comment on an unchanged line is not possible. Comments are not saved across a restart.
- Delete and rename are shown for changes the agent made itself. A proposed change cannot delete or rename a file yet.
- Large diffs with more than 1,000 edits show as one removed block and one added block.

## Tests
- `tests/checkpoints.rs`: the review lists changed, added, removed and renamed files with the text on both sides. It is empty for an untouched folder. It leaves out the text of binary and large files. Undoing a delete and a rename puts the files back.
- `tests/store.rs`: the restore point of a run survives a restart.
- `desktop/src/edits.check.ts`: two edits far apart show as two small changes. It also covers a moved line, Windows line endings, folded stretches, a very large file and the text of a comment.
- `tests/live_review.rs` (ignored, uses the signed-in Claude account): a real Claude Code turn deleted, renamed and created files in a trusted folder. The review listed all three. An untouched file was not listed. Undo put the files back.

The panel ran in the built app with a seeded run. A comment was added and shown. The delete and the rename were undone.

## Remaining
- A live run through the built app with a signed-in account, from the question to the panel.
- Codex. The checkpoint and the panel are the same for both providers. The live test covers Claude Code only.
