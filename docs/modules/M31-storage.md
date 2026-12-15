# M31 Persistent storage and M26 recovery foundation

Release: MVP 1, milestone 1. [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md) gives the status.

## Scope

The Rust core owns `messy-bun.db` in the app data folder.

- `runs` stores the chat identity, the provider and account, the native session, the model, the effort, the project, the question, the answer, the steps, the status, the times and the review decisions. The native session and the evidence cursor stay attached to the run that owns them.
- `projects` stores the folders, their instructions and the time each folder was last opened.
- `command_requests` and `execution_evidence` keep the records that later modules write.
- Account profiles use folders for each provider. Account labels, the selected account and the selected project use persistent WebView settings.
- A migration appends a schema version in `PRAGMA user_version`. The store refuses a newer version before it changes the journal mode.
- While history is open, the desktop holds an exclusive OS lock beside the database. It takes the lock before it opens SQLite or starts recovery.
- The legacy WebView import keeps valid chats, steps and decisions. SQLite records the completion in the import transaction. If WebView cannot fit an archive copy, the source stays intact. Later retries leave completed imports alone. The import also saves the folders of the imported chats.
- M03 deletes the saved data of one folder in one transaction.

## Recovery rules (M26 foundation)
- The app records the run before the provider process starts. If it cannot record the run, the run does not start.
- The app saves the answer about once each second and again at the end.
- When the app starts, a run that is still marked running becomes `uncertain` if it could write. Otherwise it becomes `interrupted`.
- The app resends nothing. Retry is an action of the person.
- The app refuses a follow-up whose folder differs from the rest of its chat.

## Security
No table holds credentials. Questions and answers are content of the person. They stay on this computer.

## Windows MVP 1 verification

Checked on Windows 11 on 2026-12-16.

| Criterion | Evidence |
|---|---|
| History and settings survive a restart | The native Tauri build showed the migrated chat in its sidebar. A clean shutdown and a new start kept the chat, the project instructions and the account label. |
| A schema upgrade keeps the data | The locked Rust suite upgraded file-backed fixtures from versions 1 to 5 to version 6. Each version had 12,000 synthetic turns. The suite checked schema parity with a new database, the content of every turn, the project instructions, foreign-key integrity and a second open. A newer fixture was refused and stayed identical byte for byte. |
| Legacy chats import once | The running desktop imported WebView history that had a malformed sibling. The valid chat kept its steps and decisions. Rust verified that a replay after a deletion leaves the chat deleted. The WebView self-check covered a failed import, a full archive quota and a later successful archive. |
| One desktop process owns storage recovery | Two real desktop processes started against the same test database. The second got a lock error. The first still saw the seeded run as running. After a shutdown and a new start, recovery marked the fixture interrupted. |
| Build and regression checks | Rust formatting, core Clippy, desktop Clippy, the locked Rust suite, the desktop build and the WebView task self-check passed. |

The desktop checks used a dedicated app profile and synthetic records. M26 covers crash recovery during a signed-in provider turn.

## Reuse

`rusqlite` 0.37.0 with bundled SQLite supplies the database. The upgrade-path tests of Emdash guided the coverage of old versions. The migrations and fixtures were written for Messy Bun.
