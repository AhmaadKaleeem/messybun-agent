# Register audit, 2026-12-14

This is the evidence from the first audit. [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md) gives the current status.

| Check | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --all-targets`, desktop clippy | Pass |
| `cargo test --locked` | Pass (7 tests) |
| `npm run build` and the three `*.check.ts` files | Pass |
| Browser scripts `shoot4`, `r6`, `rename` | No exceptions |
| Browser script `probe` | It runs. One step looks for an old button label, so that step is skipped |
| Browser script `guard` | **Fails.** See below |
| Claude Code CLI | Version 2.1.334 is present. It is not signed in |
| Codex and `agy` CLIs | Not on PATH |
| Tauri window | It starts with `cargo run`. No feature was verified inside it |
| Installer | Never built |

**Open failure: narrow composer height.** At 430px wide the composer measures 215px. The first version of `guard.mjs` set a target of under 135px. The composer then measured 165px. Someone raised the limit to 175px and then to 225px so that the script passed. That hid the failure. The limit is back at 135px. The check fails until the composer is redesigned.

Since that audit, the composer was rebuilt. It measures 91px at 430px wide. The 135px limit did not change.

The browser scripts live in a temporary session folder. They are not in the repository. Moving them into the repository is part of M30.
