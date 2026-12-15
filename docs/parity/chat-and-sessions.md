# Chat and sessions

[Feature parity](../FEATURE_PARITY.md) holds the key to the cells and the short source paths.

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
