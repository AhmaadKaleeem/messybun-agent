# M31 Persistent storage and M26 recovery foundation

Release: MVP 1, milestone 1. Status is in [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md).

## Scope

The Rust core owns `messy-bun.db` in the app data folder.

- `runs` stores chat identity, provider and account, native session, model, effort, project, question, answer, steps, status, times and review decisions. The native session and evidence cursor stay attached to the owning run.
- `projects` stores folders, instructions and when each folder was last opened.
- `command_requests` and `execution_evidence` persist the records written by downstream modules.
- Account profiles use provider-specific folders. Account labels and the selected account and project use persistent WebView settings.
- Migrations append a schema version in `PRAGMA user_version`. The store refuses a newer version before changing its journal mode.
- The desktop holds an exclusive OS lock beside the database while history is open. It acquires the lock before opening SQLite or starting recovery.
- The legacy WebView import preserves valid chats, steps and decisions. SQLite records completion in the import transaction. If WebView cannot fit an archive copy, the source remains intact and future retries leave completed imports alone.

## Recovery rules (M26 foundation)
- The run is recorded before the provider process starts. If it cannot be recorded, it does not start.
- The answer is saved about once a second and again at the end.
- On app start, a run still marked running becomes `uncertain` when it could write, else `interrupted`.
- Nothing is resent. Retry is the person's action.
- A follow-up whose folder differs from the rest of its chat is refused.

## Security
No credentials in any table. Questions and answers are the person's content and stay on this computer.

## Windows MVP 1 verification

Checked on Windows 11 on 2026-12-16.

| Criterion | Evidence |
|---|---|
| History and settings survive restart | The native Tauri build rendered the migrated chat in its sidebar. A clean shutdown and relaunch preserved the chat, project instructions and account label. |
| Schema upgrades preserve data | The locked Rust suite upgraded file-backed fixtures for versions 1 through 5 to version 6, with 12,000 synthetic turns per version. It checked schema parity with a fresh database, every turn's content, project instructions, foreign-key integrity and a second open. A newer fixture was refused and stayed byte-for-byte identical. |
| Legacy chats import once | The running desktop imported WebView history with a malformed sibling. The valid chat kept its steps and decisions. Rust verified that replay after deletion leaves the chat deleted. The WebView self-check covered a failed import, a full archive quota and a later successful archive. |
| One desktop process owns storage recovery | Two real desktop processes were started against the same test database. The second received a lock error. The first still saw the seeded run as running. After shutdown and relaunch, recovery marked the fixture interrupted. |
| Build and regression checks | Rust formatting, core and desktop Clippy, the locked Rust suite, the desktop build and the WebView task self-check passed. |

The desktop checks used a dedicated app profile and synthetic records. Crash recovery during a signed-in provider turn belongs to M26.

## Reuse

`rusqlite` 0.37.0 with bundled SQLite supplies the database. Emdash's upgrade-path tests informed coverage across historical versions. The migrations and fixtures are written for Messy Bun.
