# M03 Projects

Release: MVP 1, milestone 1. [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md) gives the status.

## Scope
- The history database saves the folders that the person opens. The folder that was opened last comes first.
- The person can open a folder that exists or make a new folder in the Windows folder window.
- The left list shows each saved folder as an environment with its own chats. A click on a folder starts a new chat there. Add folder opens another folder.
- A click on Remove for a folder asks first. Remove from list hides the folder. Its chats, instructions and version history stay saved. Delete saved data erases its chats, evidence, command records, instructions, notes and version history. The app refuses this while a chat in that folder is working. The files in the folder are never touched.
- Each folder can have instructions. The core adds them to every question about that folder.
- A chat belongs to one folder. If the person chooses another folder, a new chat starts. The core refuses a follow-up that points to a different folder.

Git status and worktrees belong to M17. Remote environments stay hidden until M28.

## Security
The core checks that the folder exists before it uses the folder. Instructions have a limit of 16 KiB. They come only from the person and never from project files.

## Tests
`tests/store.rs` covers these cases.
- Saved folders and instructions survive a restart.
- The length limit holds.
- A follow-up into another folder is refused.
- Delete saved data leaves other folders alone, and the app refuses it while a chat works.
- Imported old chats save their folders.

`tests/checkpoints.rs` checks that the version history of a folder is deleted and that the folder is not touched.

## Reuse
Nothing was copied. The project features of Happier and Emdash depend on their own servers and schemas.

## Remaining
- Walkthrough in the built Tauri window. On 2026-12-16 the screen ran in the browser pane with faked commands. The folder list showed, a folder was chosen, the remove dialog asked and was confirmed, and the list updated.
