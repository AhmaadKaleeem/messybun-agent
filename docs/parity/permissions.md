# Permissions and safety

[Feature parity](../FEATURE_PARITY.md) holds the key to the cells and the short source paths.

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
