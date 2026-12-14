# Feature parity

> The "Messy Bun today" column and the release order below are out of date. [MODULES.md](MODULES.md) wins.

Checked 2026-12-14. Compares the Codex desktop app (now inside the ChatGPT desktop app), the Claude Code desktop app (Code tab of Claude desktop) and Google Antigravity (the 2.x app; IDE extensions only where noted) with Messy Bun today.

## Permanent native capability requirement

Messy Bun discovers and preserves existing native configuration for Codex, Claude Code and Antigravity wherever the runtime supports it and the active permissions have been qualified. This includes built-in and custom skills, plugins and extensions, MCP servers, hooks, native tools, custom agents, commands, project instructions, account and project configurations, models, reasoning settings and provider-specific features. Users should be able to reuse supported setup without reinstalling it.

Discovery uses provider-supported interfaces or safe local metadata. Discovery does not activate an extension, run a hook, connect an MCP server, copy credentials or grant permission. Account and workspace boundaries apply independently to each provider. Unsupported and restricted features remain visible as unavailable where appropriate. Claude's current restriction on skills and MCP is temporary until M14 can enforce approval and workspace boundaries. Dedicated integration management is MVP 2. [Runtime specifications](MODULES.md#group-2-native-providers-and-accounts)

## How to read this

- **Yes / Partial / No**: found in the cited documentation, or (Messy Bun column) in the code.
- **?**: unverified. Not found in the pages checked. It does not mean the product lacks it.
- **Messy Bun today** comes from the source code. Nothing has been run live against a signed-in provider (see [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md)).
- **Size**: work needed in Messy Bun. S is days, M one to two weeks, L more. These are rough estimates.
- **Reuse source** was chosen from file names and licences, not from a code review. Open the file before adopting it. **new** means build new. **native** means the provider already does it and Messy Bun only has to show or pass it through.
- Short paths under `references/`:
  - `em:` = `emdash/apps/emdash-desktop/src/core/` (Apache-2.0)
  - `hp:` = `happier/apps/` (MIT)
  - `cz:` = `cezar/packages/` (MIT)
  - `cx:` = `claudexor/packages/` (MIT)
  - `ad:` = `agent-deck/` (MIT, Go)
  - `ork:` = `orkestra/src/orkestra/` (Apache-2.0, Python)
  - `acp:` = `agent-client-protocol/` (Apache-2.0, Rust schema)
- Most reuse is TypeScript, Go or Python. The core must be Rust (D-003), so core items are ports, not copies.

## Chat and sessions

| Feature | Codex | Claude Code | Antigravity | Messy Bun today | Reuse source | Size |
|---|---|---|---|---|---|---|
| Answer appears as it is written | Yes | Yes | Yes | Yes | have | S |
| Stop a running answer | Yes | Yes | Yes | Yes | have | S |
| Choose model and thinking level | Yes | Yes | Yes | Yes | have | S |
| Ask a follow-up in the same conversation | Yes | Yes | Yes | No (one question per run; session id is stored but unused) | `cx:harness-codex/src/continuity.ts`, `cx:harness-claude/src/continuity.ts` | M |
| Saved history that survives restart | Yes | Yes | Yes | Partial (newest 100 tasks in browser storage) | `em:services/app-db/node/schema.ts` (schema ideas) | M |
| Send a correction or queue a message while it works | Yes | Yes | Yes | No | `cx:harness-codex/src/app-server-steer.ts`, `cx:harness-claude/src/live-input.ts` | M |
| Branch (fork) a conversation | Yes | Yes | Yes | No | `hp:cli/src/backends/codex/appServer/nativeFork.ts` | M |
| Side question that stays out of the main thread | ? | Yes | Yes | No | new | M |
| Search past conversations | Yes | ? | Yes | No | `ad:internal/session/global_search.go` | S |
| Rename, archive, restore | Yes | Yes | ? | Partial (delete only) | new | S |
| Attach files and images, paste or drag in | Yes | Yes | Yes | No | `cz:web/src/components/composer/composer-attachments.ts` | M |
| Point at a file with `@` | ? | Yes | Yes | No | `em:features/conversations/api/browser/chat/workspace-file-mention-provider.ts` | S |
| Slash commands | Yes | Yes | Yes | No | `hp:ui/sources/sync/domains/input/slashCommands/parseSessionSlashCommand.ts` | S |
| Speak instead of type | Yes | ? | Yes | No | `cz:web/src/components/composer/dictation.ts` | M |
| Agent asks you a multiple-choice question | ? | ? | Yes | No | `hp:ui/sources/components/tools/renderers/workflow/AskUserQuestionView.tsx` | M |
| Show the steps the agent takes (files read, commands run) | Yes | Yes | Yes | No (answer text only) | `hp:ui/sources/components/tools/catalog` | M |
| Context-used meter and compact | ? | Yes | Yes | No | `hp:ui/sources/components/sessions/agentInput/components/AgentInputContextUsageBadge.tsx`, `cx:harness-codex/src/app-server-compaction.ts` | S |
| Notification when done or waiting | Yes | Yes | Yes | No | `ad:internal/desknotify/desknotify.go` (idea; use the Tauri notification plugin) | S |
| Readable formatted answer, copy button | Yes | Yes | Yes | Partial (no links or tables) | new | S |

Sources: [Codex changelog](https://learn.chatgpt.com/docs/changelog), [Codex settings](https://learn.chatgpt.com/docs/reference/settings), [Codex features](https://learn.chatgpt.com/docs/features), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity changelog](https://antigravity.google/docs/changelog), [Antigravity features](https://antigravity.google/docs/features.md).

## Projects

| Feature | Codex | Claude Code | Antigravity | Messy Bun today | Reuse source | Size |
|---|---|---|---|---|---|---|
| Choose a folder to work in | Yes | Yes | Yes | Yes | have | S |
| Saved list of projects, switch between them | Yes | Yes | Yes | Partial (remembers the last folder only) | `em:features/projects/node/operations/create-project.ts` | M |
| Several folders in one conversation | ? | Yes | Yes | No | native | S |
| Quick chat with no folder | Yes | ? | Yes | No | new | S |
| Standing instructions file per project (AGENTS.md, CLAUDE.md, rules) | Yes | Yes | Yes | No screen (and Claude runs ignore settings files) | new | S |
| Memory carried between conversations | Yes (opt in) | Yes | Partial (`/learn` rules) | No | native; `mem0` only if native is not enough | M |
| Import setup and chats from another tool | Partial (CLI `/import`) | ? | ? | No | `em:features/workbench/browser/onboarding/import-state.ts` | M |

Sources: [Codex app](https://learn.chatgpt.com/docs/app), [Codex memories](https://learn.chatgpt.com/docs/customization/memories), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity settings](https://antigravity.google/docs/settings/), [Antigravity features](https://antigravity.google/docs/features.md).

## Editing and diff review

| Feature | Codex | Claude Code | Antigravity | Messy Bun today | Reuse source | Size |
|---|---|---|---|---|---|---|
| Agent creates and changes files | Yes | Yes | Yes | No (read only by design) | `cx:harness-codex/src/sandbox.ts`, `cx:harness-claude/src/access-args.ts` | M |
| See what changed, line by line | Yes | Yes | Yes | No | `em:features/source-control/browser/diff-view`, `cx:core/src/diff.ts` | M |
| Comment on a changed line and send it back | Yes | Yes | Yes | No | `em:features/source-control/api/browser/diff-view/stores/draft-comments-store.ts` | M |
| Accept or reject each change | Partial (revert) | Yes (Manual mode) | Yes (IDE) | No | `cx:workspace/src/revert.ts` | M |
| Undo: go back to an earlier point | Partial (revert) | ? in desktop (CLI has rewind) | Partial (conversation undo) | No | `cx:workspace/src/object-revert.ts`, `ad:internal/git/task_checkpoint.go` | M |
| Ask another agent to review the changes | Yes | Yes | ? | No | `cx:orchestrator/src/diffReview.ts` | M |
| Commit and push | ? | ? | Yes | No | `hp:cli/src/scm/backends/git` | M |
| Create and follow a pull request | Yes | Yes | Yes | No | `em:features/github` | L |
| Open and preview files (documents, images, PDF, notebooks) | Yes | Yes (can edit) | Yes | No | `em:features/editor` | M |
| Open in another editor or in the file manager | ? | Yes | ? | No | new (Tauri opener) | S |

Sources: [Codex code review](https://learn.chatgpt.com/docs/code-review.md), [Codex changelog](https://learn.chatgpt.com/docs/changelog), [Claude desktop](https://code.claude.com/docs/en/desktop), [Claude checkpointing](https://code.claude.com/docs/en/checkpointing), [Antigravity editor review](https://antigravity.google/docs/ide/review-changes-editor/), [Antigravity changelog](https://antigravity.google/docs/changelog).

## Permissions and safety

| Feature | Codex | Claude Code | Antigravity | Messy Bun today | Reuse source | Size |
|---|---|---|---|---|---|---|
| Read-only mode | Yes | Partial (Plan mode) | ? | Yes | have | S |
| Ask before changing or running something | Yes | Yes | Yes | No (approvals off) | `cx:harness-codex/src/app-server-approvals.ts`, `hp:ui/sources/components/tools/shell/permissions/PermissionPromptCard.tsx` | L |
| Simple safety levels to pick from | Yes | Yes | Yes (Request Review, Auto, Turbo) | No (one fixed level) | `hp:cli/src/backends/codex/utils/permissionModePolicy.ts` | S |
| Automatic check that only asks about risky actions | Yes | Yes | Yes | No | native | S |
| "Always allow" rules you can review and remove | ? | Yes | Yes | No | `acp:docs/rfds/v2/permission-requests.mdx` (model), `hp:cli/src/agent/acp/permissions` | M |
| Show a plan before doing anything | ? | Yes | Yes | No | native | S |
| Operating-system sandbox for commands | Yes | ? | Yes | Partial (Codex read-only sandbox; Claude tool list) | native; `ad:internal/sandboxguard` | M |
| Internet off by default for commands | Yes | ? | Yes | Yes for Codex, no web tools for Claude | have | S |
| Admin policy for managed computers | Yes | Yes | Yes | No | new | M |

Sources: [Codex approvals](https://learn.chatgpt.com/docs/agent-approvals-security), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity permissions](https://antigravity.google/docs/permissions).

## Terminal

| Feature | Codex | Claude Code | Antigravity | Messy Bun today | Reuse source | Size |
|---|---|---|---|---|---|---|
| Built-in terminal in the project folder | Yes | Yes | Yes | No | `hp:cli/src/daemon/terminalPty/terminalPtySessionManager.ts`, `hp:ui/sources/components/sessions/terminal/SessionEmbeddedTerminalPane.web.tsx` | M |
| Several terminals | Yes | ? | Yes | No | same as above | S |
| Agent can read terminal output | Yes | ? | ? | No | `hp:cli/src/daemon/terminalPty/terminalUrlDetection.ts` (partial) | M |

Sources: [Codex terminal](https://learn.chatgpt.com/docs/integrated-terminal), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity changelog](https://antigravity.google/docs/changelog).

## Browser and preview

| Feature | Codex | Claude Code | Antigravity | Messy Bun today | Reuse source | Size |
|---|---|---|---|---|---|---|
| Built-in browser to preview a page | Yes | Yes | Yes | No | `cz:web/src/routes/task-preview/browser-view.tsx` | M |
| Start the app's dev server from the workspace | ? | Yes | ? | No | `em:features/preview-servers` | M |
| Agent clicks and tests the page itself | Yes | Yes | Yes | No | native (provider browser tools) | L |
| Point at part of a page and comment | Yes | Yes | ? | No | `cz:web/src/routes/task-preview/design-notes.ts` | M |
| Agent controls other desktop apps | Yes | Yes | ? | No | native | L |

Sources: [Codex browser](https://developers.openai.com/codex/app/browser), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity features](https://antigravity.google/docs/features.md).

## Tasks and parallel agents

| Feature | Codex | Claude Code | Antigravity | Messy Bun today | Reuse source | Size |
|---|---|---|---|---|---|---|
| Several tasks running at once | Yes | Yes | Yes | Yes | have | S |
| Board showing what is working, done or saved | Yes (Activity) | Yes | Yes | Yes (columns per account) | have | S |
| Separate copy of the project per task (Git worktree) | Yes | Yes | Yes | No | `cz:cezar/src/git-worktree.ts`, `ork:workspace/worktrees.py`, `ad:internal/git/worktreeinclude.go` | M |
| Helper agents inside a task, visible to you | Yes | Yes | Yes | No | `cz:web/src/routes/task-thread/subagent-dock.ts`, `hp:cli/src/backends/claude/remote/sidechains` | M |
| Large scripted multi-agent runs | ? | Yes (workflows) | Yes (Dynamic Workflows) | No | `ork:kernel/scheduler.py` (ideas) | L |
| Agent suggests follow-up work | Yes | Yes | ? | No | new | S |
| One session can read or message another | ? | Yes | Partial (conversation API) | No | `ad:cmd/agent-deck/session_handoff.go` | M |
| Recover safely after a crash without sending twice | ? | ? | Yes (auto-resume) | Yes (marked "Stopped early", not re-sent) | have | S |

Sources: [Codex worktrees](https://learn.chatgpt.com/docs/environments/git-worktrees), [Codex subagents](https://learn.chatgpt.com/docs/agent-configuration/subagents.md), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity features](https://antigravity.google/docs/features.md), [Antigravity changelog](https://antigravity.google/docs/changelog).

## Scheduling

| Feature | Codex | Claude Code | Antigravity | Messy Bun today | Reuse source | Size |
|---|---|---|---|---|---|---|
| Run a task on a timetable | Yes | Yes | Yes (Automations) | No | `cz:cezar/src/automations/schedule-runner.ts`, `em:features/automations` | M |
| Repeat inside the same conversation | Yes | ? in desktop | Yes | No | `cz:cezar/src/automations/deferred-start.ts` | S |
| Run history and "needs attention" list | Yes | Yes | ? | No | `em:features/automations/api/automation-run.ts` | S |
| Catch up missed runs, keep computer awake | Partial (sleep setting, not Windows) | Yes | ? | No | new | S |
| Start from an event (email, Slack, GitHub) | Partial (web and mobile) | Yes (cloud) | ? | No | `cz:cezar/src/automations/github-poller.ts` | L |

Sources: [Codex scheduled tasks](https://learn.chatgpt.com/docs/automations?surface=app), [Claude scheduled tasks](https://code.claude.com/docs/en/desktop-scheduled-tasks), [Antigravity changelog](https://antigravity.google/docs/changelog).

## Accounts and usage

| Feature | Codex | Claude Code | Antigravity | Messy Bun today | Reuse source | Size |
|---|---|---|---|---|---|---|
| Sign in with your own subscription | Yes | Yes | Yes | Partial (Codex and Claude; CLI must already be installed) | have | S |
| Install the missing tool for you | Yes (bundled) | Yes (bundled) | Yes (bundled) | No | `em:features/agents/browser/components/agent-selector/agent-install-button.tsx` | M |
| Several accounts side by side | ? | ? (third-party tools suggest no) | ? | Yes (not verified live) | have | S |
| Remaining quota and reset time | Yes | Yes | Yes | No | `hp:cli/src/backends/codex/appServer/readCodexRateLimitsSnapshot.ts`, `cz:cezar/src/core/claude-usage-status.ts`, `ad:internal/quota/claude.go` | M |
| Token use history | Yes | ? | ? | No | `em:features/usage` | M |
| Use your own API key | Yes | ? in desktop | Yes (personal) | No (refused on purpose) | new | S |
| Antigravity as a provider | n/a | n/a | n/a | No | `hp:cli/src/backends/agy`, `cx:harness-agy/src`; `agy acp` mode with `acp:agent-client-protocol-schema` | L |
| Pick the best account or agent automatically | n/a | n/a | n/a | No | `cx:budget/src`, `agent-router` | L |

Sources: [Codex usage limits](https://help.openai.com/en/articles/20001625-understanding-chatgpt-and-codex-usage-limits), [Codex settings](https://learn.chatgpt.com/docs/reference/settings), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity settings](https://antigravity.google/docs/settings/), [Antigravity changelog](https://antigravity.google/docs/changelog).

Note: `cx:cli/src/claude-oauth-usage.ts` exists, but its name suggests it reads the provider's sign-in token. Check it against the rule that credentials stay with the provider CLI before using it.

## Extensions, MCP and skills

| Feature | Codex | Claude Code | Antigravity | Messy Bun today | Reuse source | Size |
|---|---|---|---|---|---|---|
| Connect outside tools (MCP, connectors) | Yes | Yes | Yes | No (switched off for Claude) | `em:features/mcp` | L |
| Skills | Yes | Yes | Yes | No | `em:features/skills` | M |
| Plugin store | Yes | Yes | Yes | No | `hp:cli/src/backends/codex/appServer/pluginAndSkillCatalog.ts` | L |
| Hooks (your own scripts at key moments) | ? | Yes | Yes | No | native | M |
| Custom helper agents | ? | Yes | Yes | No | new | M |

Sources: [Codex features](https://learn.chatgpt.com/docs/features), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity features](https://antigravity.google/docs/features.md).

## Remote and mobile

| Feature | Codex | Claude Code | Antigravity | Messy Bun today | Reuse source | Size |
|---|---|---|---|---|---|---|
| Watch and approve from your phone | Yes | Yes | Yes | No | `cz:cezar/src/relay`, `happy` | L |
| Phone notifications | ? | ? | Yes (browser push) | No | `cz:web/src/routes/settings/phone-notifications.tsx`, `hp:cli/src/activity/notifications` | M |
| Run in the cloud while your computer is off | Yes | Yes | Yes | No | native | L |
| Work on another machine over SSH | Yes | Yes | Yes | No | `em:features/machines` | L |
| Work inside WSL on Windows | Yes | Yes | Yes | No | new | M |

Sources: [Codex remote connections](https://learn.chatgpt.com/docs/remote-connections), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity features](https://antigravity.google/docs/features.md), [Antigravity changelog](https://antigravity.google/docs/changelog).

## Settings and ease of use

| Feature | Codex | Claude Code | Antigravity | Messy Bun today | Reuse source | Size |
|---|---|---|---|---|---|---|
| Theme and text size | Yes | ? | Yes | Partial (follows the system light or dark) | new | S |
| Keyboard shortcuts you can change | Yes | ? | Yes | Partial (fixed shortcuts) | `em:primitives/keybindings` | S |
| Command menu | ? | ? | Yes | Yes (Ctrl+K) | have | S |
| Settings screen with search | Partial (screen; search ?) | Partial (screen; search ?) | Yes | No (accounts screen only) | `em:features/settings` | M |
| First-run guide in plain words | ? | ? | Yes (Knowledge Work layout) | Yes (three steps and examples) | have | S |
| App updates itself | Yes | ? | ? | No | `em:features/updates` (idea; use the Tauri updater) | M |

Sources: [Codex settings](https://learn.chatgpt.com/docs/reference/settings), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity settings](https://antigravity.google/docs/settings/), [Antigravity changelog](https://antigravity.google/docs/changelog).

## Recommended build order

Each release is one small slice that a non-technical person can use and understand. Do not start the next until the current one has been run live.

| Release | What the person gets | Contains |
|---|---|---|
| R0 "It works on my computer" | A real answer from a real account | The pending live Codex and Claude runs. Find the CLIs however they were installed, or offer to install them. Code looks only for `codex.exe` and `claude.exe` on PATH, so a `.cmd` shim install is likely missed (from reading the code, not tested). Revisit the fixed 5-minute run limit. |
| R1 "Keep talking" | Follow-up questions that survive a restart | Native resume, SQLite history, project list, search. |
| R2 "Show me what it is doing" | Trust while waiting | Step list (files read, commands), notification when done, plain-language errors, context meter. |
| R3 "Let it help, safely" | The agent can change files | Ask-before-changing cards, two levels ("Ask me first", "Read only"), plan first. |
| R4 "See and undo" | Nothing is lost | Changed-files view in plain words, keep or undo per file, restore point before every run. Must not depend on the folder already using Git. |
| R5 | Bring your files | Attach and drag in files and images, `@` file, document preview. |
| R6 | Know your limits | Remaining quota and reset time per account. |
| R7 | Do several things safely | Separate project copy per task, follow-up suggestions, side question. |
| R8 | Do it on a schedule | Daily or weekly tasks with run history and catch-up. |
| R9 | Third provider | Antigravity, read only first (D-009). Try `agy acp` before anything else. |
| Later | Developer depth | Preview browser, terminal, Git and pull requests, MCP, skills, plugins, phone access, routing, cloud and SSH. |

R3 and R4 should ship together if possible: letting the agent change files without an easy undo is the main risk for this audience.

## Open question for the owner

[PRODUCT.md](../PRODUCT.md) says the users are developers. This list orders work for non-technical users, as requested. If developers come first, move terminal, Git, worktrees and diff comments up, and move document preview down.

## Not verified

- Every **?** cell above.
- Version-specific Antigravity and Codex details: parts of the changelogs, the Claude desktop page and other long pages were longer than what was read.
- Several Codex and Antigravity rows rest on search-result summaries of official pages (worktrees, remote connections, terminal, memories, browser, code review, subagents, usage limits, editor review), not a full read of the page.
- None of the three products was installed or tried. All claims about them are from documentation.
- Reuse sources were not opened or tested. Code graphs existed for only five reference repositories.
