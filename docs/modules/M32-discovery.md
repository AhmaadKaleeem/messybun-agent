# M32 Runtime discovery and sign-in

Release: MVP 1, milestone 1. Status is in [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md).

## Scope

The app finds Codex CLI, Claude Code and Git on Windows. It checks absolute PATH directories and the usual native, npm, WinGet and Git install directories. Accounts shows the discovered provider's version and how to get a missing tool. Version checks run under M01 with a 15-second deadline, a bounded output buffer and a successful exit requirement.

## Install from Accounts

Install requires confirmation. The app starts WinGet directly in its own console and waits for its exit result. It selects `OpenAI.Codex` or `Anthropic.ClaudeCode` by exact ID from the WinGet source, requests user scope, enables prompts and skips upgrades. WinGet presents its own agreements and any installation prompts. The app allows one installer at a time, reports failure and refreshes discovery after success. Check again also refreshes the version.

## Native sign-in

Codex App Server opens the provider's approved HTTPS sign-in page through the Windows browser launcher and waits for completion with the matching attempt ID. Claude Code starts its own `auth login` flow. Both use the selected profile. The provider owns credentials and the user completes sign-in on the provider's page.

## Related modules

M04 and M05 qualify completed account login and discover provider-specific capabilities under the [native capability requirement](../FEATURE_PARITY.md#permanent-native-capability-requirement). M13 owns integration management. Antigravity comes with M06. Git discovery supports M17.

## Reuse

`which` 8.0.7 resolves executables. The Windows install locations follow Cezar's Claude launcher.
