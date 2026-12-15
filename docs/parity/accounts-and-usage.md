# Accounts and usage

[Feature parity](../FEATURE_PARITY.md) holds the key to the cells and the short source paths.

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
