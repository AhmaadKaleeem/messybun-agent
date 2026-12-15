# Feature parity

Checked 2026-12-14. Compares the Codex desktop app (now inside the ChatGPT desktop app), the Claude Code desktop app (Code tab of Claude desktop) and Google Antigravity (the 2.x app; IDE extensions only where noted) as planning input. What Messy Bun does today is in [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md).

## Permanent native capability requirement

Messy Bun discovers and preserves existing native configuration for Codex, Claude Code and Antigravity wherever the runtime supports it and the active permissions have been qualified. This includes built-in and custom skills, plugins and extensions, MCP servers, hooks, native tools, custom agents, commands, project instructions, account and project configurations, models, reasoning settings and provider-specific features. Users should be able to reuse supported setup without reinstalling it.

Discovery uses provider-supported interfaces or safe local metadata. Discovery does not activate an extension, run a hook, connect an MCP server, copy credentials or grant permission. Account and workspace boundaries apply independently to each provider. Unsupported and restricted features remain visible as unavailable where appropriate. Claude's current restriction on skills and MCP is temporary until M14 can enforce approval and workspace boundaries. Dedicated integration management is MVP 2. [Runtime specifications](MODULES.md#group-2-native-providers-and-accounts)

**Acceptance, per runtime.** A skill, plugin, MCP server, hook, custom agent, command and project instruction file that works in the provider's own tool also works from Messy Bun under a permission mode that allows it, or is shown as unavailable with the reason.

## How to read this

- **Yes / Partial / No**: found in the cited documentation.
- **?**: unverified. Not found in the pages checked. It does not mean the product lacks it.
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

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Answer appears as it is written | Yes | Yes | Yes | have | S |
| Stop a running answer | Yes | Yes | Yes | have | S |
| Choose model and thinking level | Yes | Yes | Yes | have | S |
| Ask a follow-up in the same conversation | Yes | Yes | Yes | `cx:harness-codex/src/continuity.ts`, `cx:harness-claude/src/continuity.ts` | M |
| Saved history that survives restart | Yes | Yes | Yes | `em:services/app-db/node/schema.ts` (schema ideas) | M |
| Send a correction or queue a message while it works | Yes | Yes | Yes | `cx:harness-codex/src/app-server-steer.ts`, `cx:harness-claude/src/live-input.ts` | M |
| Branch (fork) a conversation | Yes | Yes | Yes | `hp:cli/src/backends/codex/appServer/nativeFork.ts` | M |
| Side question that stays out of the main thread | ? | Yes | Yes | new | M |
| Search past conversations | Yes | ? | Yes | `ad:internal/session/global_search.go` | S |
| Rename, archive, restore | Yes | Yes | ? | new | S |
| Attach files and images, paste or drag in | Yes | Yes | Yes | `cz:web/src/components/composer/composer-attachments.ts` | M |
| Point at a file with `@` | ? | Yes | Yes | `em:features/conversations/api/browser/chat/workspace-file-mention-provider.ts` | S |
| Slash commands | Yes | Yes | Yes | `hp:ui/sources/sync/domains/input/slashCommands/parseSessionSlashCommand.ts` | S |
| Speak instead of type | Yes | ? | Yes | `cz:web/src/components/composer/dictation.ts` | M |
| Agent asks you a multiple-choice question | ? | ? | Yes | `hp:ui/sources/components/tools/renderers/workflow/AskUserQuestionView.tsx` | M |
| Show the steps the agent takes (files read, commands run) | Yes | Yes | Yes | `hp:ui/sources/components/tools/catalog` | M |
| Context-used meter and compact | ? | Yes | Yes | `hp:ui/sources/components/sessions/agentInput/components/AgentInputContextUsageBadge.tsx`, `cx:harness-codex/src/app-server-compaction.ts` | S |
| Notification when done or waiting | Yes | Yes | Yes | `ad:internal/desknotify/desknotify.go` (idea; use the Tauri notification plugin) | S |
| Readable formatted answer, copy button | Yes | Yes | Yes | new | S |

Sources: [Codex changelog](https://learn.chatgpt.com/docs/changelog), [Codex settings](https://learn.chatgpt.com/docs/reference/settings), [Codex features](https://learn.chatgpt.com/docs/features), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity changelog](https://antigravity.google/docs/changelog), [Antigravity features](https://antigravity.google/docs/features.md).

## Projects

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Choose a folder to work in | Yes | Yes | Yes | have | S |
| Saved list of projects, switch between them | Yes | Yes | Yes | `em:features/projects/node/operations/create-project.ts` | M |
| Several folders in one conversation | ? | Yes | Yes | native | S |
| Quick chat with no folder | Yes | ? | Yes | new | S |
| Standing instructions file per project (AGENTS.md, CLAUDE.md, rules) | Yes | Yes | Yes | new | S |
| Memory carried between conversations | Yes (opt in) | Yes | Partial (`/learn` rules) | native; `mem0` only if native is not enough | M |
| Import setup and chats from another tool | Partial (CLI `/import`) | ? | ? | `em:features/workbench/browser/onboarding/import-state.ts` | M |

Sources: [Codex app](https://learn.chatgpt.com/docs/app), [Codex memories](https://learn.chatgpt.com/docs/customization/memories), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity settings](https://antigravity.google/docs/settings/), [Antigravity features](https://antigravity.google/docs/features.md).

## Editing and diff review

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Agent creates and changes files | Yes | Yes | Yes | `cx:harness-codex/src/sandbox.ts`, `cx:harness-claude/src/access-args.ts` | M |
| See what changed, line by line | Yes | Yes | Yes | `em:features/source-control/browser/diff-view`, `cx:core/src/diff.ts` | M |
| Comment on a changed line and send it back | Yes | Yes | Yes | `em:features/source-control/api/browser/diff-view/stores/draft-comments-store.ts` | M |
| Accept or reject each change | Partial (revert) | Yes (Manual mode) | Yes (IDE) | `cx:workspace/src/revert.ts` | M |
| Undo: go back to an earlier point | Partial (revert) | ? in desktop (CLI has rewind) | Partial (conversation undo) | `cx:workspace/src/object-revert.ts`, `ad:internal/git/task_checkpoint.go` | M |
| Ask another agent to review the changes | Yes | Yes | ? | `cx:orchestrator/src/diffReview.ts` | M |
| Commit and push | ? | ? | Yes | `hp:cli/src/scm/backends/git` | M |
| Create and follow a pull request | Yes | Yes | Yes | `em:features/github` | L |
| Open and preview files (documents, images, PDF, notebooks) | Yes | Yes (can edit) | Yes | `em:features/editor` | M |
| Open in another editor or in the file manager | ? | Yes | ? | new (Tauri opener) | S |

Sources: [Codex code review](https://learn.chatgpt.com/docs/code-review.md), [Codex changelog](https://learn.chatgpt.com/docs/changelog), [Claude desktop](https://code.claude.com/docs/en/desktop), [Claude checkpointing](https://code.claude.com/docs/en/checkpointing), [Antigravity editor review](https://antigravity.google/docs/ide/review-changes-editor/), [Antigravity changelog](https://antigravity.google/docs/changelog).

## Permissions and safety

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Read-only mode | Yes | Partial (Plan mode) | ? | have | S |
| Ask before changing or running something | Yes | Yes | Yes | `cx:harness-codex/src/app-server-approvals.ts`, `hp:ui/sources/components/tools/shell/permissions/PermissionPromptCard.tsx` | L |
| Simple safety levels to pick from | Yes | Yes | Yes (Request Review, Auto, Turbo) | `hp:cli/src/backends/codex/utils/permissionModePolicy.ts` | S |
| Automatic check that only asks about risky actions | Yes | Yes | Yes | native | S |
| "Always allow" rules you can review and remove | ? | Yes | Yes | `acp:docs/rfds/v2/permission-requests.mdx` (model), `hp:cli/src/agent/acp/permissions` | M |
| Show a plan before doing anything | ? | Yes | Yes | native | S |
| Operating-system sandbox for commands | Yes | ? | Yes | native; `ad:internal/sandboxguard` | M |
| Internet off by default for commands | Yes | ? | Yes | have | S |
| Admin policy for managed computers | Yes | Yes | Yes | new | M |

Sources: [Codex approvals](https://learn.chatgpt.com/docs/agent-approvals-security), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity permissions](https://antigravity.google/docs/permissions).

## Terminal

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Built-in terminal in the project folder | Yes | Yes | Yes | `hp:cli/src/daemon/terminalPty/terminalPtySessionManager.ts`, `hp:ui/sources/components/sessions/terminal/SessionEmbeddedTerminalPane.web.tsx` | M |
| Several terminals | Yes | ? | Yes | same as above | S |
| Agent can read terminal output | Yes | ? | ? | `hp:cli/src/daemon/terminalPty/terminalUrlDetection.ts` (partial) | M |

Sources: [Codex terminal](https://learn.chatgpt.com/docs/integrated-terminal), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity changelog](https://antigravity.google/docs/changelog).

## Browser and preview

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Built-in browser to preview a page | Yes | Yes | Yes | `cz:web/src/routes/task-preview/browser-view.tsx` | M |
| Start the app's dev server from the workspace | ? | Yes | ? | `em:features/preview-servers` | M |
| Agent clicks and tests the page itself | Yes | Yes | Yes | native (provider browser tools) | L |
| Point at part of a page and comment | Yes | Yes | ? | `cz:web/src/routes/task-preview/design-notes.ts` | M |
| Agent controls other desktop apps | Yes | Yes | ? | native | L |

Sources: [Codex browser](https://developers.openai.com/codex/app/browser), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity features](https://antigravity.google/docs/features.md).

## Tasks and parallel agents

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Several tasks running at once | Yes | Yes | Yes | have | S |
| Board showing what is working, done or saved | Yes (Activity) | Yes | Yes | have | S |
| Separate copy of the project per task (Git worktree) | Yes | Yes | Yes | `cz:cezar/src/git-worktree.ts`, `ork:workspace/worktrees.py`, `ad:internal/git/worktreeinclude.go` | M |
| Helper agents inside a task, visible to you | Yes | Yes | Yes | `cz:web/src/routes/task-thread/subagent-dock.ts`, `hp:cli/src/backends/claude/remote/sidechains` | M |
| Large scripted multi-agent runs | ? | Yes (workflows) | Yes (Dynamic Workflows) | `ork:kernel/scheduler.py` (ideas) | L |
| Agent suggests follow-up work | Yes | Yes | ? | new | S |
| One session can read or message another | ? | Yes | Partial (conversation API) | `ad:cmd/agent-deck/session_handoff.go` | M |
| Recover safely after a crash without sending twice | ? | ? | Yes (auto-resume) | have | S |

Sources: [Codex worktrees](https://learn.chatgpt.com/docs/environments/git-worktrees), [Codex subagents](https://learn.chatgpt.com/docs/agent-configuration/subagents.md), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity features](https://antigravity.google/docs/features.md), [Antigravity changelog](https://antigravity.google/docs/changelog).

## Scheduling

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Run a task on a timetable | Yes | Yes | Yes (Automations) | `cz:cezar/src/automations/schedule-runner.ts`, `em:features/automations` | M |
| Repeat inside the same conversation | Yes | ? in desktop | Yes | `cz:cezar/src/automations/deferred-start.ts` | S |
| Run history and "needs attention" list | Yes | Yes | ? | `em:features/automations/api/automation-run.ts` | S |
| Catch up missed runs, keep computer awake | Partial (sleep setting, not Windows) | Yes | ? | new | S |
| Start from an event (email, Slack, GitHub) | Partial (web and mobile) | Yes (cloud) | ? | `cz:cezar/src/automations/github-poller.ts` | L |

Sources: [Codex scheduled tasks](https://learn.chatgpt.com/docs/automations?surface=app), [Claude scheduled tasks](https://code.claude.com/docs/en/desktop-scheduled-tasks), [Antigravity changelog](https://antigravity.google/docs/changelog).

## Accounts and usage

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Sign in with your own subscription | Yes | Yes | Yes | have | S |
| Install the missing tool for you | Yes (bundled) | Yes (bundled) | Yes (bundled) | `em:features/agents/browser/components/agent-selector/agent-install-button.tsx` | M |
| Several accounts side by side | ? | ? (third-party tools suggest no) | ? | have | S |
| Remaining quota and reset time | Yes | Yes | Yes | `hp:cli/src/backends/codex/appServer/readCodexRateLimitsSnapshot.ts`, `cz:cezar/src/core/claude-usage-status.ts`, `ad:internal/quota/claude.go` | M |
| Token use history | Yes | ? | ? | `em:features/usage` | M |
| Use your own API key | Yes | ? in desktop | Yes (personal) | new | S |
| Antigravity as a provider | n/a | n/a | n/a | `hp:cli/src/backends/agy`, `cx:harness-agy/src`; `agy acp` mode with `acp:agent-client-protocol-schema` | L |
| Pick the best account or agent automatically | n/a | n/a | n/a | `cx:budget/src`, `agent-router` | L |

Sources: [Codex usage limits](https://help.openai.com/en/articles/20001625-understanding-chatgpt-and-codex-usage-limits), [Codex settings](https://learn.chatgpt.com/docs/reference/settings), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity settings](https://antigravity.google/docs/settings/), [Antigravity changelog](https://antigravity.google/docs/changelog).

Note: `cx:cli/src/claude-oauth-usage.ts` exists, but its name suggests it reads the provider's sign-in token. Check it against the rule that credentials stay with the provider CLI before using it.

## Extensions, MCP and skills

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Connect outside tools (MCP, connectors) | Yes | Yes | Yes | `em:features/mcp` | L |
| Skills | Yes | Yes | Yes | `em:features/skills` | M |
| Plugin store | Yes | Yes | Yes | `hp:cli/src/backends/codex/appServer/pluginAndSkillCatalog.ts` | L |
| Hooks (your own scripts at key moments) | ? | Yes | Yes | native | M |
| Custom helper agents | ? | Yes | Yes | new | M |

Sources: [Codex features](https://learn.chatgpt.com/docs/features), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity features](https://antigravity.google/docs/features.md).

## Remote and mobile

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Watch and approve from your phone | Yes | Yes | Yes | `cz:cezar/src/relay`, `happy` | L |
| Phone notifications | ? | ? | Yes (browser push) | `cz:web/src/routes/settings/phone-notifications.tsx`, `hp:cli/src/activity/notifications` | M |
| Run in the cloud while your computer is off | Yes | Yes | Yes | native | L |
| Work on another machine over SSH | Yes | Yes | Yes | `em:features/machines` | L |
| Work inside WSL on Windows | Yes | Yes | Yes | new | M |

Sources: [Codex remote connections](https://learn.chatgpt.com/docs/remote-connections), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity features](https://antigravity.google/docs/features.md), [Antigravity changelog](https://antigravity.google/docs/changelog).

## Settings and ease of use

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Theme and text size | Yes | ? | Yes | new | S |
| Keyboard shortcuts you can change | Yes | ? | Yes | `em:primitives/keybindings` | S |
| Command menu | ? | ? | Yes | have | S |
| Settings screen with search | Partial (screen; search ?) | Partial (screen; search ?) | Yes | `em:features/settings` | M |
| First-run guide in plain words | ? | ? | Yes (Knowledge Work layout) | have | S |
| App updates itself | Yes | ? | ? | `em:features/updates` (idea; use the Tauri updater) | M |

Sources: [Codex settings](https://learn.chatgpt.com/docs/reference/settings), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity settings](https://antigravity.google/docs/settings/), [Antigravity changelog](https://antigravity.google/docs/changelog).

## Not verified

- Every **?** cell above.
- Version-specific Antigravity and Codex details: parts of the changelogs, the Claude desktop page and other long pages were longer than what was read.
- Several Codex and Antigravity rows rest on search-result summaries of official pages (worktrees, remote connections, terminal, memories, browser, code review, subagents, usage limits, editor review), not a full read of the page.
- None of the three products was installed or tried. All claims about them are from documentation.
- Reuse sources were not opened or tested. Code graphs existed for only five reference repositories.
