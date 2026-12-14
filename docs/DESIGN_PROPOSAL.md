# Design direction proposal

Status: **full IDE-style workbench with progressive panels, direction approved by the owner, 2026-12-14. Screens not yet approved.** No app screen has been changed.

Mockups: `.impeccable/mocks/workbench/index.html`, one file with sample data. Pick a state with `?s=`. Screenshots at 1440, 1024 and 430 are beside it, named `<state>-<width>.png`. Buttons that only illustrate do nothing.

| Required state | `?s=` |
|---|---|
| Empty workspace | `empty` |
| Active conversation | `conversation` |
| Parallel agents | `agents` |
| Workflow plan | `plan` |
| File review, expanded | `review` |
| Local Git history | `history`, `history-nogit`, `discard` |
| Account management | `accounts` |
| Environment selection | `environment` |
| Terminal drawer and file panel | `terminal` |
| Settings | `settings` |

## What the current app gets wrong for the full product

- The message box carries folder, account, model and effort. At 430px it is 215px tall against a 135px target.
- Accounts appear in the sidebar, the start screen and the picker.
- The start screen is a centred chatbot greeting with example chips.
- There is no place for history, terminal, several agents or a plan.
- Most text is the same size and the same grey.

## Workbench

| Need | Where it lives |
|---|---|
| Environment | Top left. Folders on this computer, separate copies (Git worktrees), and Remote marked "Not available yet" |
| Tasks | Left. Needs you, Working, Done, All past tasks |
| Conversation | Centre, always the largest area |
| Changes, History, Plan, Files | Right panel, resizable, can be closed |
| Full file review | Takes the centre and right panel, side by side. One column when narrow |
| Terminal | Drawer under the conversation, resizable, closed until asked |
| Accounts and usage | Own page. The message box has a quick account switch |
| Model and effort | One control beside the account. Manual in MVP 1 |
| Settings | Own page, reached from the top |
| Command execution | Step in the conversation showing command, folder, output, exit status and Stop. Approval asks in place. Not yet mocked |
| Narrow windows | One panel at a time, chosen from Tasks, Chat, Details |

A new person with one provider sees tasks, conversation and message box. Plan and parallel work appear when there is something to show.

## Going back

History shows commits and save points in one list, told apart in words. Uncommitted work can be discarded file by file. A commit that is only on this computer can be undone or returned to. A published commit offers only a new commit that reverses it. Every one of these makes a save point first. A folder without Git has save points only.

## Settings

| Section | Holds | Lands with |
|---|---|---|
| Permissions | File change mode per project, allowed commands | M14 |
| Runtimes | Found tools, versions, how to install | M32 |
| Checkpoints | How long they are kept, what is excluded | M16 |
| Appearance | Text size. Dark theme only for now | M02 |
| Integrations | GitHub now, others when built | M17 |
| Privacy | What stays here, what goes to a provider, delete history | M31 |
| Diagnostics | Problem report with secrets removed | M30 |

## Permission wording

The interface names the active mode wherever files can change.

| Mode | Wording | Available |
|---|---|---|
| Read only | "Agents can read your files. Nothing changes." | Now |
| Propose changes | "Your files change only if you press Keep." | Now |
| Edit files directly | "Agents can edit files in this folder. A save point is made first." | After the file modification gate |

## Look

Dark graphite surfaces, the logo colours with one job each, IBM Plex Sans, plain words, no colons or dashes in interface text, no coloured dots.

## Measured in the mockups

Message box height is 90px at 430 and 100px at 1024 and 1440. This is a mockup result. The app itself still measures 215px and that failure stays open until M02.

## Not covered yet

Command output and approval, interrupted run after a crash, attachments, search results, first run sign in, error and offline states, and light theme. Views for plans, parallel agents and suggested accounts are MVP 2.
