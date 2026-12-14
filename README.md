# Messy Bun Agent

A local Windows desktop workspace for Codex and Claude Code on your own project folders. You pick the service, account, model and effort, keep one conversation going, and nothing in your files changes until you say yes. Google Antigravity is planned.

**This is early work in progress, not a release.** There is no installer yet.

## What works today

| Capability | State |
|---|---|
| Read-only questions with Claude Code and Codex, streamed, with Stop | Tried against signed-in accounts |
| Proposed changes with Keep and Undo | Tested with stand-in data |
| Version history (checkpoints) with compare and restore | Tested on real folders |
| Local commits, history, differences and putting a file back | Tested on real folders, not yet used in the app window |
| Projects, project instructions, chats, search | Tested with stand-in data |
| Several accounts per service | Tested with stand-in data |
| Sign in from inside the app | Reaches the provider's page. A full sign in has not been tried yet |
| Usage limits and model list | Claude checked live (limits are not always reported). Codex model list checked live, Codex usage tested with stand-in data |
| Install button for a missing tool | Built, not run to the end |
| Switching between Claude and Codex in one chat | Live check not finished |
| Running project commands, file edits by the tools, terminal, attachments, remote access | Not built |

## What you need

- Windows 11
- Git
- [Claude Code](https://code.claude.com/docs) and or [Codex](https://developers.openai.com/codex/cli), signed in with your own account

## Safety

- Sign in happens on the provider's own page, through the provider's own program. Messy Bun does not read or store passwords or tokens.
- Codex and Claude run read only. A change they propose is written only after you press Keep, with a checkpoint saved first.
- Claude Code signs in the way you set it up. When that is a paid API key, the Accounts page says so and use is billed to your key. Codex needs your own subscription.
- Read-only limits come from the providers' own tool restrictions. They have not been tested against a hostile prompt.
- Nothing is pushed or published for you.

## Reused code

Code and assets reused from other projects are listed in [THIRD_PARTY.md](THIRD_PARTY.md).
