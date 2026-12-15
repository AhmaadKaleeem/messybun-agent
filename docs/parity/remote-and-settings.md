# Remote and mobile

[Feature parity](../FEATURE_PARITY.md) holds the key to the cells and the short source paths.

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
