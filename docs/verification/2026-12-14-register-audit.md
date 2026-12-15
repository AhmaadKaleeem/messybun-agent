# Register audit, 2026-12-14

Evidence from the first audit. Current status is in [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md).

| Check | Result |
|---|---|
| `cargo fmt --check`, `cargo clippy --all-targets`, desktop clippy | Pass |
| `cargo test --locked` | Pass (7 tests) |
| `npm run build` and the three `*.check.ts` files | Pass |
| Browser scripts `shoot4`, `r6`, `rename` | No exceptions |
| Browser script `probe` | Runs, but one step looks for an old button label and is skipped |
| Browser script `guard` | **Fails.** See below |
| Claude Code CLI | 2.1.334 present, not signed in |
| Codex and `agy` CLIs | Not on PATH |
| Tauri window | Starts with `cargo run`; no feature verified inside it |
| Installer | Never built |

**Open failure: narrow composer height.** At 430px wide the composer measures 215px. The target in the first version of `guard.mjs` was under 135px. It measured 165px at that time, and the limit was later raised to 175px and then 225px so that the script passed. That hid the failure. The limit is back at 135px and the check fails until the composer is redesigned.

Since that audit the composer was rebuilt and measures 91px at 430px wide, with the 135px limit unchanged.

The browser scripts live in a temporary session folder, not in the repository. Moving them into the repository is part of M30.
