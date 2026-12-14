# M32 Runtime discovery and sign-in

Status: **fixture-tested.** MVP 1, milestone 1. Built 2026-12-14.

## Scope
`src/discovery.rs` finds `codex`, `claude` and `git`, including `.cmd` shims from package managers. It searches PATH, then the native, npm, winget and Git install folders, and returns only absolute paths. Relative PATH entries are ignored so a project folder cannot plant a tool. `version` runs `--version` under M01.

Accounts shows each installed tool's version and, when missing, the address to get it. Sign in opens the tool's own visible window.

Antigravity is added with its adapter (M06). Git is used from M17.

## Install on request
The owner asked for this on 2026-12-15. When a provider tool is missing, Accounts offers Install. It says what will be downloaded and waits for a yes, then runs the official winget package (`OpenAI.Codex` or `Anthropic.ClaudeCode`) in a visible window. Package names are fixed in the app. The app does not accept licence terms for the person and does not ask for administrator rights. Git cannot be installed this way.

## Reuse
`which` 8 (MIT, dependency). Install folders and the reason for them follow `cezar/packages/cezar/src/core/claude-bin.ts` (MIT).

## Tests
`tests/discovery.rs`: a `.cmd` shim in a folder with spaces is found and reports its version; relative folders are ignored and the message says how to install.

## Remaining
- Live, 2026-12-15: an npm install of Codex 0.177.4 ran through its `.cmd` shim: version, signed-in state and model list (`tests/live_codex.rs`).
- Live: the Install button has not been run to the end, because both tools were already installed.
- Sign in of a real account is checked with M04 and M05.
# Native configuration discovery

Runtime lookup extends to existing provider configurations and supported capability inventory under the [permanent parity requirement](../FEATURE_PARITY.md#permanent-native-capability-requirement). Use the selected account's native home and current project. Discovery reads metadata through supported interfaces and does not activate integrations or read provider credentials.

