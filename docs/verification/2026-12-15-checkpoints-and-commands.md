# Checkpoints, commands and direct edits, 2026-12-15

Windows 11, Codex 0.177.4, branch `feat/mvp1-next`, not yet committed. Current status is in [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md).

| Check | Result |
|---|---|
| `cargo fmt --check` and `cargo clippy --all-targets -D warnings`, core and desktop | Pass |
| `cargo test --locked` | 62 passed, 0 failed, 11 ignored (they need a signed-in provider or the sandbox) |
| `cargo test --locked --test live_commands -- --ignored` | 4 passed |
| `cargo test --locked --test live_edits -- --ignored`, Claude Code 2.1.334 | 1 passed |
| Choice for direct edits in headless Chrome with a fake backend | Sent with the turn when chosen, absent for Codex, no overflow. At 430 wide it sits in the sideways scrolling row |
| `npm run build`, the `*.check.ts` files, desktop `cargo build` | Pass |
| Commands box in headless Chrome with a fake backend, 1280 and 430 wide | No overflow, nothing ran before Run, Stop sent the cancel, no console errors |
| Built app window | Not tried |

## Sandbox modes compared

The same probe in both modes, run from a throwaway folder.

| Attempt | `unelevated` | `elevated` |
|---|---|---|
| Write outside the project | Refused | Refused |
| Network with proxy settings cleared | **Reached** | Refused |
| Write through a junction, write to the registry, start a process through WMI | Refused | Refused |
| Read a file outside the project | Allowed | Allowed |

`unelevated` was run with an empty Codex folder. `elevated` used the Codex setup already on this computer.
