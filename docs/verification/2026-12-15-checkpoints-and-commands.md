# Checkpoints, commands and direct edits, 2026-12-15

Environment: Windows 11, Codex 0.177.4, branch `feat/mvp1-next`. [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md) gives the current status.

| Check | Result |
|---|---|
| `cargo fmt --check` and `cargo clippy --all-targets -D warnings`, core and desktop | Pass |
| `cargo test --locked` | 62 passed, 0 failed, 11 ignored (they need a signed-in provider or the sandbox) |
| `cargo test --locked --test live_commands -- --ignored` | 4 passed |
| `cargo test --locked --test live_edits -- --ignored`, Claude Code 2.1.334 | 1 passed |
| The choice for direct edits, in headless Chrome with a fake backend | It is sent with the turn when chosen. It is absent for Codex. There is no overflow. At 430 wide it sits in the row that scrolls sideways |
| `npm run build`, the `*.check.ts` files, desktop `cargo build` | Pass |
| The Commands box, in headless Chrome with a fake backend, at 1280 and 430 wide | No overflow. Nothing ran before Run. Stop sent the cancel. No console errors |
| Built app window | Not tried |

## Sandbox modes compared

The same probe ran in both modes, from a throwaway folder.

| Attempt | `unelevated` | `elevated` |
|---|---|---|
| Write outside the project | Refused | Refused |
| Network with the proxy settings cleared | **Reached** | Refused |
| Write through a junction, write to the registry, start a process through WMI | Refused | Refused |
| Read a file outside the project | Allowed | Allowed |

The `unelevated` run used an empty Codex folder. The `elevated` run used the Codex setup that already exists on this computer.
