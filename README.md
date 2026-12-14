# Messy Bun Agent

A local Windows desktop workspace for Codex and Claude Code on your own project folders. You pick the service, account, model and effort, keep one conversation going, and nothing in your files changes until you say yes. Google Antigravity is planned.

The core is Rust. The desktop app is Tauri 2 with React and TypeScript.

**This is early work in progress, not a release.** There is no installer yet.

## What works today

| Capability | State |
|---|---|
| Read-only questions with Claude Code and Codex, streamed, with Stop | Tried against signed-in accounts |
| Proposed changes with Keep and Undo | Tested with stand-in data |
| Version history (checkpoints) with compare and restore | Tested with real Git |
| Local commits, history, differences and putting a file back | Tested with real Git, not yet used in the app window |
| Projects, project instructions, chats, search | Tested with stand-in data |
| Several accounts per service | Tested with stand-in data |
| Sign in from inside the app | Reaches the provider's page. A full sign in has not been tried yet |
| Usage limits and model list | Claude checked live (limits are not always reported). Codex model list checked live, Codex usage tested with stand-in data |
| Install button for a missing tool (through winget) | Built, not run to the end |
| Switching between Claude and Codex in one chat | Live check not finished |
| Running project commands, file edits by the tools, terminal, attachments, remote access | Not built |

[docs/IMPLEMENTATION_STATUS.md](docs/IMPLEMENTATION_STATUS.md) has the evidence for each line.

## Requirements

- Windows 11 with the WebView2 runtime
- Rust (stable, edition 2024)
- Node.js 22 or newer
- Git
- [Claude Code](https://code.claude.com/docs) and or [Codex](https://developers.openai.com/codex/cli), signed in with your own account

## Build and run

```powershell
Set-Location desktop
npm.cmd ci
npm.cmd run build
cargo build --locked --manifest-path src-tauri/Cargo.toml
& .\src-tauri\target\debug\messy-bun-desktop.exe
```

A terminal check of the Codex connection, without starting a turn:

```powershell
cargo run --locked -- doctor
```

## Test

```powershell
cargo fmt --check
cargo clippy --all-targets
cargo test --locked
```

Some tests talk to the installed tools and are skipped by default. A few of them use your model quota.

```powershell
cargo test --locked --test live_continuity -- --ignored
```

## Safety

- Sign in happens on the provider's own page. Messy Bun does not read or store passwords or tokens.
- Codex and Claude run read only. A change they propose is written only after you press Keep, with a checkpoint saved first.
- The app refuses to run with an API key or endpoint override set, so your subscription is used.
- Read-only limits come from the providers' own sandbox and tool restrictions. They have not been tested against a hostile prompt.
- Nothing is pushed or published for you.

## Layout

| Path | Holds |
|---|---|
| `src/` | Rust core: processes, providers, accounts, storage, checkpoints, Git |
| `tests/` | Core tests |
| `desktop/src/` | Interface |
| `desktop/src-tauri/` | Desktop shell and commands |
| `docs/` | Product requirements, module specifications and status |

Where to read next: [PRODUCT.md](PRODUCT.md), [DESIGN.md](DESIGN.md), [ENGINEERING.md](ENGINEERING.md), [docs/MODULES.md](docs/MODULES.md), [docs/MVP-EXECUTION.md](docs/MVP-EXECUTION.md).

## Reused code

Source taken or adapted from other projects, and every dependency added by a module, is recorded in [THIRD_PARTY.md](THIRD_PARTY.md) with licences in `licenses/`.
