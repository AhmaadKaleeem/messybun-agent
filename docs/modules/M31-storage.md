# M31 Persistent storage and M26 recovery foundation

Status: **fixture-tested.** MVP 1, milestone 1. Built 2026-12-14.

## Scope
SQLite file `messy-bun.db` in the app data folder, owned by the core (`src/store.rs`).
- `runs`: one row per turn, with chat, provider, account, model, effort, folder, question, answer, native session ID, status, times and the Keep or Skip decisions.
- `projects`: folder, instructions, last opened. Used by M03.
- Schema version in `PRAGMA user_version`. Migrations are appended, never edited. A newer database is refused.

Not included, and why:
- No accounts table. A profile is a folder on disk, and a table would be a second source of truth.
- No sessions table. A chat ID and the native session ID on each run cover MVP 1 so far. M11 adds one if resume needs it.
- No events table until M10 has events to record.
- Screen settings (chosen account, account names) stay in WebView storage, which already survives restarts.

## Recovery rules (M26 foundation)
- The run is recorded before the provider process starts. If it cannot be recorded, it does not start.
- The answer is saved about once a second and again at the end.
- On app start, a run still marked running becomes `uncertain` when it could write, else `interrupted`. All runs are read-only today.
- Nothing is resent. Retry is the person's action.
- A follow-up whose folder differs from the rest of its chat is refused.

## Security
No credentials in any table. Questions and answers are the person's content and stay on this computer.

## Tests
`tests/store.rs`: cut off run after restart, reused ID, wrong folder, one-time import, decisions, delete. `src/store.rs`: schema upgrade keeps data, older app refuses newer data.

## Reuse
`rusqlite` 0.37 with bundled SQLite (MIT, dependency). Version 0.37 rather than the newest to avoid its browser SQLite default. Schema written for Messy Bun; nothing copied from Emdash, whose tables serve tasks, pull requests and SSH.

## Remaining
- Single instance lock: a second window would mark the first window's running turns as cut off. The first window then records the true result.
- The built app was started on 2026-12-14 and created `messy-bun.db`. Killing it during a live turn needs a signed-in provider.
