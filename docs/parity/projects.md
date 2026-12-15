# Projects

[Feature parity](../FEATURE_PARITY.md) holds the key to the cells and the short source paths.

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
