# M15 Review of changes

Release: MVP 1. [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md) gives the status.

## Two kinds of change
- **Proposed changes.** In a folder that is not trusted, the agent proposes exact text replacements, file deletes and file renames. The person keeps or skips each one. Nothing is written until Keep. Undo puts the text, the deleted file or the old name back. A delete keeps the text of the file for Undo, so it works for text files up to 200 KB only. A rename never replaces a file and never leaves the folder.
- **Changes the agent made itself.** In a trusted folder the agent writes with its own tools. The app saves a checkpoint first (M16) and keeps its id with the run. After the run, a review panel lists each file the agent changed.

## The review panel (2026-12-17)
- It lists files as added, removed, changed or renamed. A rename names the old path. A file that moved and changed shows as one removal and one addition.
- A changed text file shows the lines that changed. Unchanged stretches fold away, with three lines kept beside each change. The diff is the shortest list of added and removed lines.
- A file that is not text, or is over 200 KB, is listed without its text. The panel lists at most 200 files and says how many it left off.
- Undo puts one file back from the checkpoint. For a rename, both paths go back together. The app saves the current state first, so an undo can be undone in History.
- The files are already in the folder. The panel has no Keep button, because there is nothing to write.
- The person can comment on an added or removed line. Comments wait in the chat. The next question carries them to the agent with the file, the line number and the line text. The chat shows how many comments went with the question.
- The panel compares the checkpoint before the run with a checkpoint taken when the run ended. A later run does not show up in it. After an Undo, the end checkpoint is taken again, so the undone file leaves the list.
- Both checkpoint ids are stored with the run, so the panel is still there after a restart.
- Comments are kept on the computer until they are sent or removed, so they survive a restart.
- A file that changed only in line endings or file settings says so.

## Limits
- The panel has no Keep button. The files are already in the folder, so there is nothing to write.
- Undo puts the file back to the state before that run. If a later run changed the same file, Undo drops that later change as well.
- A comment needs an added or removed line.
- A diff with more than 1,000 edits shows as one removed block and one added block.
- A proposed delete of a file over 200 KB, or a file that is not text, is refused.

## Tests
- `tests/checkpoints.rs`: the review lists changed, added, removed and renamed files with the text on both sides. It is empty for an untouched folder. It leaves out the text of binary and large files. Undoing a delete and a rename puts the files back.
- `tests/store.rs`: the restore point of a run survives a restart.
- `desktop/src/edits.check.ts`: two edits far apart show as two small changes. It also covers a moved line, Windows line endings, folded stretches, a very large file and the text of a comment.
- `tests/live_review.rs` (ignored, uses the signed-in Claude account): a real Claude Code turn deleted, renamed and created files in a trusted folder. The review listed all three. An untouched file was not listed. Undo put the files back.

The panel ran in the built app with a seeded run. A comment was added and shown. The delete and the rename were undone.

## Tests
- `tests/checkpoints.rs`: the review lists changed, added, removed and renamed files with the text on both sides. It stops at the end checkpoint when one is given. It leaves out the text of binary and large files. Undoing a delete and a rename puts the files back.
- `tests/store.rs`: both checkpoints of a run survive a restart.
- `tests/edits.rs`: a delete keeps the text for Undo. A rename moves the file and Undo moves it back. Both refuse missing files, folders, `.git`, paths outside the folder and a name that is taken.
- `desktop/src/edits.check.ts`: two edits far apart show as two small changes. It also covers a moved line, Windows line endings, folded stretches, a very large file, the text of a comment, and delete and rename blocks in order.
- `tests/live_review.rs` (ignored, uses the signed-in accounts): a real Claude Code turn and a real Codex turn deleted, renamed and created files in a trusted folder. The review listed all three for both. An untouched file was not listed. Undo put the files back.

Checked in the built app on 2026-12-17 with the signed-in Claude Code account:
- A question in a trusted folder, the agent's three changes, and the panel. Undo of the delete and the rename. The panel after a restart listed only the file still changed.
- A comment on a line, a restart, then a question. The agent named the file, the line and the text of the comment.
- In a folder that is not trusted, the agent proposed a delete and a rename. Keep, then Undo, put both files back.
- Codex in the built app: the same question in a trusted folder. Codex asked before each of the delete, the rename and the create. The panel listed all three and Undo put them back. After Undo the panel was gone.
