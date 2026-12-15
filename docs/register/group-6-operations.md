# Group 6. Access and operations

[Module register](../MODULES.md). How to read an entry: **Now** is current status. **Reuse** names candidate files, their main dependencies and the method. **Accept** is the test that closes the module. Methods are Dependency, Copy, Extract, Bridge, Port and New.

### M28 Remote access and phone pairing
- **Remote control (MVP 2).** Device pairing and revocation, live streaming, approvals, starting and stopping tasks, switching provider and account, reviewing changes, notifications and continuing a session.
- **Depends on.** M31, M14. Part of the original MVP.
- **Reuse.** `happy/packages/happy-cli/src/api/encryption.ts` (247 lines) and the Happier server auth (60 files) for design; Port to Rust with Axum (D-013, proposed).
- **Security.** Authenticated, encrypted, revocable. No unauthenticated daemon.
- **Accept.** A phone approves a change, and a revoked phone is refused.

### M29 Notifications and scheduled tasks
- **Schedules.** Scheduled workflows run queued work (M20) in the background and notify on completion or failure. Complex schedules stay after MVP 2.
- **Background acceptance.** A run started before the window is closed finishes and notifies.
- **Depends on.** M31, M20.
- **Reuse.** `happier/apps/ui/src-tauri/src/desktop_notification.rs` (215 lines, Rust and Tauri, **Copy candidate**). `cezar/packages/cezar/src/automations/scheduler.ts` (469 lines, Port).
- **Security.** Scheduled runs cannot gain permissions the person did not grant.
- **Accept.** A scheduled read-only task runs once and notifies.
- **Release.** Notifications in MVP 2. Complex scheduled workflows are outside the MVP.

### M30 Installer, diagnostics and updates
- **Depends on.** M02, M32.
- **Reuse.** Tauri bundler and updater plugin (Dependency). `happier/apps/ui/src-tauri/src/app_updates/relaunch.rs` (Copy candidate).
- **Security.** Signed updates; diagnostics strip secrets.
- **Accept.** Install on a clean Windows user and update once. Finding tools is accepted in M32.
- **Release.** MVP 2. MVP 1 runs as a locally built app.
