# Engineering rules

## Principles
Reuse first. Rust owns the control plane (process lifecycle, routing, permissions, session identity, recovery, persistence); React and TypeScript own presentation. Smallest maintainable solution. Validate at boundaries. Verify before claiming.

## Rust
Stable toolchain, `cargo fmt`, `clippy`, `test`; Tokio; Serde. No `unwrap`/`expect` in recoverable paths, no unbounded tasks, no unjustified `unsafe`. Keep Tauri commands thin and validate frontend input in Rust. Split crates only at real boundaries.

## Build and run
Requirements: Rust stable (edition 2024), Node.js 22 or newer, the WebView2 runtime. In `desktop/`: `npm.cmd ci`, `npm.cmd run build`, `cargo build --locked --manifest-path src-tauri/Cargo.toml`, then run `src-tauri/target/debug/messy-bun-desktop.exe`. `cargo run --locked -- doctor` checks the Codex connection without starting a turn. Live tests are ignored by default (`-- --ignored`) and some use model quota.

## TypeScript
Strict mode, functional components, no unrestricted `any`, local state first.

## Adapters
Translate provider protocols at the adapter boundary. Unsupported capability is explicit; never fake parity.

## Security
- Credentials stay with the provider CLI or OS vault. An account profile stores a name and a config directory, never a secret.
- Read-only runs must be enforced by the runtime's own sandbox or tool list, not by prompt text.
- Treat agent output, files and tool results as untrusted. Render as text.
- Worktrees and UI labels are not security boundaries. No unauthenticated remote daemon.
- Antigravity workspace-write stays blocked (observed writing outside its workspace).

## Testing statuses
Planned, Implemented, Fixture-tested, Live-qualified, Accepted, Blocked. A fixture test is not a live test.

## Git
Small changes, `type(scope): summary`, never destroy uncommitted work.

## Reuse record
THIRD_PARTY.md lists only code and assets reused from others: source, revision, files, license and use. It carries no stack, dependency or internal design details. Before an installer ships, generate the license and notice bundle for the packaged dependencies.

## Done
Acceptance met, tests pass, failure paths handled, UI states present, docs match, reuse attributed, limitations recorded.
