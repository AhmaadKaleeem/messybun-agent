# Extensions, MCP and skills

[Feature parity](../FEATURE_PARITY.md) holds the key to the cells and the short source paths.

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Connect outside tools (MCP, connectors) | Yes | Yes | Yes | `em:features/mcp` | L |
| Skills | Yes | Yes | Yes | `em:features/skills` | M |
| Plugin store | Yes | Yes | Yes | `hp:cli/src/backends/codex/appServer/pluginAndSkillCatalog.ts` | L |
| Hooks (your own scripts at key moments) | ? | Yes | Yes | native | M |
| Custom helper agents | ? | Yes | Yes | new | M |

Sources: [Codex features](https://learn.chatgpt.com/docs/features), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity features](https://antigravity.google/docs/features.md).
