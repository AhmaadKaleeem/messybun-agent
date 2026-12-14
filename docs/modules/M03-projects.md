# M03 Projects

Status: **fixture-tested.** MVP 1, milestone 1. Built 2026-12-14.

## Scope
- Folders the person opens are saved in the history database, last opened first.
- Open an existing folder or make a new one in the Windows folder window.
- Each folder can have instructions. The core adds them to every question about that folder.
- A chat belongs to one folder. Choosing another folder starts a new chat, and the core refuses a follow-up aimed elsewhere.

Git status and worktrees belong to M17. Remote environments stay hidden until M28.

## Security
The core checks the folder exists before using it. Instructions are limited to 16 KiB and come only from the person, never from project files.

## Tests
`tests/store.rs`: saved folders and instructions after restart, length limit, follow-up into another folder refused.

## Reuse
None copied. The Happier and Emdash project features are tied to their own servers and schemas.

## Remaining
- Screen check inside the Tauri window.
- Removing a folder from the list.
