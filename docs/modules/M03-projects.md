# M03 Projects

Release: MVP 1, milestone 1. Status is in [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md).

## Scope
- Folders the person opens are saved in the history database, last opened first.
- Open an existing folder or make a new one in the Windows folder window.
- The left list shows each saved folder as an environment with its own chats. Clicking a folder starts a new chat there. Add folder opens another.
- Remove on a folder asks first. Remove from list hides it and keeps chats, instructions and version history. Delete saved data erases its chats, evidence, command records, instructions, notes and version history, and is refused while a chat there is working. The folder's files are never touched.
- Each folder can have instructions. The core adds them to every question about that folder.
- A chat belongs to one folder. Choosing another folder starts a new chat, and the core refuses a follow-up aimed elsewhere.

Git status and worktrees belong to M17. Remote environments stay hidden until M28.

## Security
The core checks the folder exists before using it. Instructions are limited to 16 KiB and come only from the person, never from project files.

## Tests
`tests/store.rs`: saved folders and instructions after restart, length limit, follow-up into another folder refused, deleting a folder's saved data leaves other folders alone and is refused while a chat works, version history deleted without touching files, imported old chats save their folders.

## Reuse
None copied. The Happier and Emdash project features are tied to their own servers and schemas.

## Remaining
- Walkthrough in the built Tauri window. The screen was driven in the browser pane with the commands faked (2026-12-16): saved folders listed, folder chosen, remove asked and confirmed, list updated.
