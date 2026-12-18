# Engineering rules

## Principles
Reuse first. Rust owns the control plane. This means process lifecycle, routing, permissions, session identity, recovery and storage. React and TypeScript own the screen. Make the smallest solution that you can maintain. Check input at every boundary. Verify before you claim.

## Rust
Use the stable toolchain with `cargo fmt`, `clippy` and `test`. Use Tokio and Serde. Do not use `unwrap` or `expect` in paths that can recover. Do not start unbounded tasks. Do not use `unsafe` without a reason. Keep Tauri commands thin. Check the input from the front end in Rust. Split crates only at a real boundary.

## Build and run
You need Rust stable (edition 2024), Node.js 22 or newer and the WebView2 runtime.

1. In `desktop/`, run `npm.cmd ci`.
2. Run `npm.cmd run build`.
3. Run `cargo build --locked --manifest-path src-tauri/Cargo.toml`.
4. Start `src-tauri/target/debug/messy-bun-desktop.exe`.

`cargo run --locked -- doctor` checks the Codex connection and does not start a turn. Live tests are ignored by default. Run them with `-- --ignored`. Some of them use model quota.

## TypeScript
Use strict mode and functional components. Do not use an unrestricted `any`. Keep state local first.

## Adapters
Translate provider protocols at the adapter boundary. Show an unsupported capability as unsupported. Never fake parity.

## Security
- Credentials stay with the provider CLI or the OS vault. An account profile stores a name and a config directory. It never stores a secret.
- The runtime enforces read-only runs with its own sandbox or tool list. Prompt text does not enforce them.
- Treat agent output, files and tool results as untrusted. Show them as text.
- Worktrees and screen labels are not security boundaries. Do not run an unauthenticated remote daemon.
- Antigravity workspace-write stays blocked. It was seen writing outside its workspace.

## Testing statuses
Planned, Implemented, Fixture-tested, Live-qualified, Accepted, Blocked. A fixture test is not a live test.

## Git
Make small changes. Never destroy uncommitted work.

Commit rules:
- Commit one finished, built and tested change at a time.
- Write the title as `type(scope): summary`, in the imperative, with 72 characters or fewer.
- Write the body in ASD-STE100 Simplified Technical English. Use sentences of 20 words or fewer, active voice and one word for one thing. Give the reason for the change, not a list of files.
- Do not commit build output, local agent files or plans.
- Run the checks before each commit. Push only when the owner asks.

## Reuse record
THIRD_PARTY.md lists only code and assets that come from others. For each one it gives the source, the revision, the files, the license and the use. It has no stack, no dependency details and no internal design details. Before an installer ships, generate the license and notice bundle for the packaged dependencies.

## Done
Work is done when all of these are true.
- The acceptance criteria pass.
- The tests pass.
- Failure paths are handled.
- The screen states exist.
- The docs match the code.
- Reused code has its credit.
- Known limits are recorded.
