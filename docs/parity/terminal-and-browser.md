# Terminal

[Feature parity](../FEATURE_PARITY.md) holds the key to the cells and the short source paths.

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
