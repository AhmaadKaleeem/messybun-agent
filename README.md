# Messy Bun Agent

Messy Bun Agent is a Windows desktop app. It puts Codex and Claude Code in one workspace.

You choose the folder, the service, the account, the model and the effort. You keep one chat across services. Nothing in your files changes until you say yes. Google Antigravity is planned.

**This is early work. It is not a release. There is no installer yet.**

## What works today

| Feature | Status |
|---|---|
| Ask Claude Code or Codex about a folder. Watch the answer arrive. Stop it at any time. | Works with real accounts |
| Folders as environments. Each folder has its own chats, instructions and history. Remove a folder from the list, or delete what the app saved for it. | Tested with sample data |
| Keep or undo each suggested change | Tested with sample data |
| Version history with compare and restore | Tested on real folders |
| Local Git. Save your work, see the history, put a file back. | Tested on real folders. Not tried in the app window. |
| More than one account for each service | Tested with sample data |
| Find Codex, Claude Code and Git on this computer. Show their versions. | Tested on a real computer |
| Sign in from the app | The sign-in start is tested on a real computer. A full sign-in is not tried. |
| Install button for a missing tool | Built. Not run to the end. |
| Usage limits and model list | Claude Code works on a real account. The Codex model list works. Codex limits are tested with sample data. |
| Switch between Claude Code and Codex in one chat | Not fully tested |
| Run a command that you type, after you approve it, in a protected area | Built and tested. Not tried in the app window. Codex must have its protected mode set up. |
| Let Claude Code change files, with a saved point first | Tested with a real account. Not tried in the app window. |
| Direct edits by Codex, terminal, attachments, remote access | Not built |

## What you need

- Windows 11
- Git
- [Claude Code](https://code.claude.com/docs), [Codex](https://developers.openai.com/codex/cli), or both. Sign in with your own account.

## Safety

- You sign in on the provider's own page. Messy Bun never sees or stores your password.
- Codex and Claude Code only read your files. A suggested change is written after you press Keep. The app saves a restore point first.
- Claude Code can change files by itself. This is off until you turn it on. It stays inside the folder. It cannot run programs. It cannot use files that can hold secrets. It cannot restore files that Git ignores.
- If Claude Code uses a paid API key, the Accounts page tells you. You then pay for each use. Codex needs your own subscription.
- The read only limit uses the rules of each tool. It was not tested against hostile instructions.
- A command that you approve can change files in your project folder and in temporary folders. It cannot use the internet. It can read other files on your computer.
- Deleting a folder from the app removes only what the app saved. It never touches your files.
- The app pushes and publishes nothing for you.

## Reused code

[THIRD_PARTY.md](THIRD_PARTY.md) lists code and assets that come from other projects.
