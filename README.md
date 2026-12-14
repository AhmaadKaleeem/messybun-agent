# Messy Bun Agent

A local Windows desktop workspace for Codex and Claude Code on your own project folders. You pick the service, account, model and effort, keep one conversation going, and nothing in your files changes until you say yes. Google Antigravity is planned.

**This is early work in progress, not a release.** There is no installer yet.

## What works today

| Feature | Where it stands |
|---|---|
| Ask Claude Code or Codex about your project, watch the answer arrive, stop it any time | Works with real accounts |
| Keep or undo each suggested change | Tested with sample data |
| Version history with compare and restore | Tested on real folders |
| Save and browse your work with local Git, and put a file back | Tested on real folders, not yet tried in the app window |
| Projects, project instructions, chats and search | Tested with sample data |
| More than one account per service | Tested with sample data |
| Sign in from inside the app | Built. A full sign in has not been tried yet |
| Usage limits and model list | Claude Code shows both on a real account. The Codex model list works, Codex limits are tested with sample data |
| Install button for a missing tool | Built, not run to the end |
| Switching between Claude Code and Codex in one chat | Not fully tested yet |
| Running commands, direct file edits by the tools, terminal, attachments, remote access | Not built yet |

## What you need

- Windows 11
- Git
- [Claude Code](https://code.claude.com/docs) and or [Codex](https://developers.openai.com/codex/cli), signed in with your own account

## Safety

- You sign in on the provider's own page. Messy Bun never sees or stores your password.
- Codex and Claude Code can only read your files. A change they suggest is written only after you press Keep, and a restore point is saved first.
- If Claude Code is set up with a paid API key, the Accounts page tells you and you pay for each use. Codex needs your own subscription.
- The read only limit relies on each tool's own restrictions. It has not been tested against hostile instructions.
- Nothing is pushed or published for you.

## Reused code

Code and assets reused from other projects are listed in [THIRD_PARTY.md](THIRD_PARTY.md).
