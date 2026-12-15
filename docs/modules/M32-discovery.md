# M32 Runtime discovery and sign-in

Release: MVP 1, milestone 1. [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md) gives the status.

## Scope

The app finds Codex CLI, Claude Code and Git on Windows. It checks the absolute PATH folders. It also checks the usual install folders of native installs, npm, WinGet and Git. The Accounts page shows the version of each tool that it finds. For a missing tool it shows how to get it. A version check runs under M01. It has a 15 second limit, a bounded output buffer and a rule that the exit must succeed.

## Install from Accounts

The person must confirm an install. The app starts WinGet directly, in its own console, and waits for the exit result. It selects `OpenAI.Codex` or `Anthropic.ClaudeCode` by exact ID from the WinGet source. It requests user scope, turns on prompts and skips upgrades. WinGet shows its own agreements and its own prompts. The app allows one installer at a time. It reports a failure. After a success it runs discovery again. Check again also refreshes the version.

## Native sign-in

The Codex App Server opens the approved HTTPS sign-in page of the provider through the Windows browser launcher. It waits for the end with the matching attempt ID. Claude Code starts its own `auth login` flow. Both use the selected profile. The provider owns the credentials. The user completes the sign-in on the page of the provider.

## Related modules

M04 and M05 qualify a completed account sign-in. They also find the capabilities of each provider, under the [native capability requirement](../FEATURE_PARITY.md#permanent-native-capability-requirement). M13 owns integration management. Antigravity comes with M06. Git discovery supports M17.

## Reuse

`which` 8.0.7 resolves executables. The Windows install folders follow the Claude launcher of Cezar.

## Verification 2026-12-16
- On this computer, discovery found Codex, Claude Code, Git and WinGet and read their versions (`--test discovery -- --ignored`).
- Each real sign-in started from an empty profile. Codex gave its official page. Claude Code waited for the person. Nobody was signed in (`--test live_sign_in -- --ignored`).
- Both WinGet package IDs exist in the WinGet source. This WinGet accepts every flag that the app passes.
- The Accounts install flow ran in the browser pane with faked commands.
- Not run: a real install and a full sign-in.
