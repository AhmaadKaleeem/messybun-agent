# Implementation status

The only record of what is built and verified. What each module owns and how it is accepted is in [MODULES.md](MODULES.md). Last updated 2026-12-17.

Basis: the module audit of 2026-12-15 comes from the code and from earlier verification evidence, not from a fresh test run of each capability. Later rows that name a new test were run on that date.

## Levels

| Level | Meaning |
|---|---|
| Implemented | Code exists, behaviour is not proved by a test |
| Fixture-tested | Tested with recorded or fake input, or a fake backend for screens |
| Integration-tested | Tested with real local processes, Git, files or database, without a signed-in provider |
| Live-qualified | Checked with a signed-in provider or in the real desktop app on this computer |
| Accepted | The owner confirmed it against the module's criteria |
| Not built | No code |

A level belongs to one capability, never to a whole module. **No module is Accepted.**

## MVP 1

| Module | Capability | Level | Not built or not verified |
|---|---|---|---|
| M01 | Start, stream, stop and clean up provider processes | Live-qualified | Windows MVP 1 criteria passed on 2026-12-16. Live desktop shutdown and recovery belong to M26. Background execution belongs to MVP 2. [Evidence](modules/M01-core.md#windows-mvp-1-closeout) |
| M31 | History, settings and legacy chat migration | Live-qualified | Windows MVP 1 verified on 2026-12-16 with an isolated desktop profile and large on-disk fixtures. [Evidence](modules/M31-storage.md#windows-mvp-1-verification) |
| M02 | Window, chat, accounts, history and commits screens | Fixture-tested | Settings page, terminal and agent panels, keyboard check inside the built app, title bar buttons and dragging, performance targets |
| M03 | Saved folders, per folder instructions, follow-up guard, remove or delete a folder with confirmation, folders as environments in the left list | Integration-tested | Added 2026-12-16: remove folder, old chats' folders saved on import. Screen driven in the browser pane with fake commands. Walkthrough in the built app. [Spec](modules/M03-projects.md) |
| M26 | Run recorded before start, cut off runs marked, no resend | Integration-tested | Killing the app during a live turn |
| M32 | Find tools, including the npm shim | Live-qualified | 2026-12-16 on this computer: Codex, Claude Code, Git and WinGet found and versions read (`--test discovery -- --ignored`). [Spec](modules/M32-discovery.md) |
| M32 | Install a missing tool through winget | Fixture-tested | 2026-12-16: both package IDs exist in the winget source and every flag is accepted by this winget. Accounts confirm, installing, recheck and version flow driven in the browser pane with the Tauri commands faked. A real install was not run, because both tools are already here outside winget and it would add a second copy |
| M32 | Sign in from inside the app | Live-qualified | 2026-12-16: both real sign-ins start with an empty profile, Codex gives its official page and Claude Code waits, nothing is signed in (`--test live_sign_in -- --ignored`). Owner still has to complete a full sign in for either provider |
| M04 | Read only turn, streaming, stop | Live-qualified | Explicit model and effort passed live on 2026-12-17. Not built: approvals, native writes. [Spec](modules/M04-codex.md) |
| M04 | Native skills, plugins, MCP, hooks, agents, commands | Implemented | Loads in a [trusted folder](modules/M14-provider-approvals.md). Skills, `AGENTS.md`, user hooks and MCP calls seen live on 2026-12-17. Folder hooks and agents seen live in Codex. Codex has no custom prompts request |
| M05 | Read only turn, streaming, stop, resume (model haiku) | Live-qualified | Approvals, native writes. [Spec](modules/M05-claude.md) |
| M05 | Native skills, plugins, MCP, hooks, agents, commands | Implemented | Loads in a [trusted folder](modules/M14-provider-approvals.md). Skills, hooks, agents, commands, `CLAUDE.md` and MCP calls seen live on 2026-12-17 |
| M07 | Add, rename, remove and check profiles | Integration-tested | Two signed-in accounts live. [Spec](modules/M07-accounts.md) |
| M07 | Order, groups, folder and model limits | Integration-tested | 2026-12-17, `tests/store.rs`: saved across restart, refusal by folder and by model, dropped on removal. In the built app: limits saved from the Accounts page, and `run_task` refused a model outside the limit. A refusal by folder and the order in the chat picker were not tried in the built app. Groups are stored and have no other use yet |
| M08 | Model list from the account | Live-qualified | |
| M08 | Effort choice passed to the provider | Live-qualified | 2026-12-17: every effort the account reports was accepted and answered. Claude: low, medium, high, xhigh, max (`live_claude`). Codex gpt-6.3-astra: low, medium, high, xhigh, max, ultra, persistent (`live_codex_turns`) |
| M10 | One transcript across providers, steps on each turn | Fixture-tested | A live Claude file read was seen. [Spec](modules/M10-conversations.md) |
| M11 | Resume a Claude session after restart | Live-qualified | [Spec](modules/M11-sessions.md) |
| M11 | Resume a Codex session, account-bound handles | Live-qualified | 2026-12-17: a follow-up resumed the same Codex session (`live_codex_turns`). Account binding is fixture-tested. Two accounts live not run |
| M23 | Bounded incremental context, notes, file receipts, command exit results | Integration-tested | File revisions and test results in the packet, a list of what was left out. [Spec](modules/M23-context.md) |
| M24 | Switch provider or account in one conversation | Live-qualified | 2026-12-17: Claude, Codex, Claude round trip passed (`live_continuity`). Switching between two accounts live not run. [Spec](modules/M24-handoffs.md) |
| M25 | Project instructions, decision and open requirement lines | Integration-tested | A screen for confirmed decisions, their source and revision, outdated entries. [Spec](modules/M25a-memory.md) |
| M16 | Save, compare, restore without touching the person's Git | Integration-tested | Restore edge cases qualified 2026-12-15. Inside the built app. [Spec](modules/M16-checkpoints.md) |
| M14 | Approval ledger, one decision per exact command | Integration-tested | [Spec](modules/M14-permissions.md) |
| M14 | Sandbox boundary and Stop for a command | Live-qualified | 2026-12-15, `cargo test --locked --test live_commands -- --ignored`. Needs Codex's protected mode |
| M14 | Commands box: type, review, run, stop | Fixture-tested | Use in the built app |
| M14 | Approvals asked by a provider, saved rules | Live-qualified | 2026-12-17, `--test live_approvals`: shell commands, Codex file change, Claude MCP call. Card, saved rule and Setup used in the built app with Claude Code |
| M14 | Three permission levels for a trusted folder | Live-qualified | 2026-12-17, `--test live_approvals`, both providers, asks when needed and never asks. [Spec](modules/M14-provider-approvals.md) |
| M04, M05 | Setup lists skills, plugins, agents, hooks and servers. Codex folder hooks and agents load | Live-qualified | 2026-12-17, `--test live_approvals` |
| M04, M05 | Plugin catalog and install | Integration-tested | 2026-12-17, one Claude Code plugin installed from the built app. Codex install not tried |
| M05 | Live steps and task list | Live-qualified | 2026-12-17, built app. Codex task list not tried |
| M05 | MCP server list, add and sign in | Integration-tested | List and add used in the built app. Sign in not tried |
| M14 | Claude Code changes files itself, off by default, checkpoint first | Live-qualified | 2026-12-15, the app's core with `--ignored` test `live_edits`. The choice on screen is fixture-tested, not tried in the built app |
| M14 | Codex changes files in a trusted folder, asks by level | Live-qualified | 2026-12-17, `--test live_approvals`: at "asks when needed" Codex asks before a write outside the folder, at "never asks" it does not. The app asks for trust when a folder is added. Not built by decision: writes in an untrusted folder. [Note](modules/M14-provider-approvals.md) |
| M15 | Proposed changes with Keep and Undo. Review of files an agent changed itself | Live-qualified | 2026-12-17. Claude Code and Codex changed files in a trusted folder and the review listed and undid them (`tests/live_review.rs`). In the built app with Claude Code: question, agent, panel, undo, comments after a restart, and a proposed delete and rename with Keep and Undo. Codex in the built app too. [Spec](modules/M15-review.md) |
| M17 | Offline init, status, commit, history, differences, put a file back, branches, undo and go back, revert, save aside, merge with conflict review, tags, worktrees, Recent actions with Undo | Integration-tested, checked in the built app | Remotes, push, pull and GitHub. A person click through of every screen. [Spec](modules/M17-git.md) |
| M12 | Attachments | Not built | |
| M18 | Terminal and file explorer | Not built | |

## Later modules

| Module | Capability | Level | Not built or not verified |
|---|---|---|---|
| M09 | Claude plan, models and usage windows | Live-qualified | Comparison with the provider's own screen. [Spec](modules/M09-quota.md) |
| M09 | Codex usage | Live-qualified | 2026-12-17: the account returned its 5 hour and weekly windows (`live_codex_turns`). Comparison with the provider's own screen |
| M06, M13, M19, M20, M21, M22, M27, M28, M29, M30 | | Not built | |

## Known limits
- Read only is enforced by Codex's sandbox and by Claude's restricted tool list. Neither was tested with a hostile prompt.
- Changes are exact text replacements. No delete or rename of files.
- Direct edits are off unless the person turns them on, and only Claude Code has them. Claude Code enforces their limits, not Windows. Files Git ignores cannot be undone.
- An approved command can read files outside the project, though it has no network.
- A missing usage value shows as not available.

## Waiting for the owner
- A full sign in through the app, and a walkthrough in the built app, including one command run.
- A second signed-in account.
- Agreement to Anthropic's Commercial Terms before a public release.

## Open failure
None. The narrow composer target (under 135px at 430 wide) is met at 91px, assertion unchanged.
