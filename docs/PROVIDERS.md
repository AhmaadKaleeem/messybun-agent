# What Codex and Claude Code expose

Research of 2026-12-14 for M04, M05, M08 and M09. Three agents read the official documentation, the openai/codex source and the reference repositories. "Checked here" means run or read on this computer (Claude Code 2.1.334). Codex is not installed, so nothing about Codex is checked here.

## Claude Code

### Checked here
The CLI answers control requests over `--input-format stream-json` without a prompt, so no model turn is used. It signs the calls itself; the app never touches a token.

| Request | Returns |
|---|---|
| `initialize` | `account` (`email`, `organization`, `subscriptionType`), `models`, `commands`, `agents`, `capabilities` |
| `list_models` | `value`, `resolvedModel`, `displayName`, `description`, `supportsEffort`, `supportedEffortLevels`, `supportsFastMode`, `overflow` (older models) |
| `get_usage` | `subscription_type`, `rate_limits_available`, `rate_limits.five_hour` and `.seven_day` (`utilization` in percent, `resets_at` ISO time), `limits[]` (`kind`, `percent`, `severity`, `resets_at`), `extra_usage`, `spend`, a weekly breakdown |

- `get_usage` and `list_models` are not in the public documentation we read. Treat their shape as unstable: parse loosely and show "unknown" when a field is missing.
- `claude auth status --json` returns `loggedIn`, `subscriptionType`, `planTier`, `loginExpiresAt`, `email`, `orgName`.
- During a run the stream also carries `rate_limit_event` with `rate_limit_info` (`status`, `resetsAt` in epoch seconds, `rateLimitType`, `utilization`, and `unifiedWindows` marked internal). `utilization` there is a fraction, not a percent. The app ignores this event today.
- Flags present: `--model`, `--effort` (`low` to `max`), `--resume`, `--fork-session`, `--session-id`, `--tools`, `--restricted`, `--include-partial-messages`, `--include-hook-events`.

### From documentation, not run
- One account per `CLAUDE_CONFIG_DIR`.
- Result message has `total_cost_usd` (a client estimate).
- Transcripts live under `<config dir>/projects/`; their format is internal and unstable.
- The status line JSON has documented `rate_limits` and `context_window` fields, but using it means editing the person's Claude settings. We do not do that.

## Codex (`codex app-server`, JSON-RPC over stdio)

The CLI reference labels the whole app server experimental. Verify every field with `codex app-server generate-json-schema` once Codex is installed.

| Need | Method or notification | Fields |
|---|---|---|
| Account and plan | `account/read`, `account/updated` | `type`, `email`, `planType` |
| Limits | `account/rateLimits/read`, `account/rateLimits/updated` | `primary` and `secondary` (`usedPercent`, `windowDurationMins`, `resetsAt`), `credits`, `spendControlReached`, `rateLimitReachedType`, `ordinaryUsageAllowed` |
| Usage history | `account/usage/read` | lifetime and daily token counts |
| Tokens and context | `thread/tokenUsage/updated` | `total`, `last`, `modelContextWindow` |
| Models | `model/list` | `id`, `displayName`, `supportedReasoningEfforts`, `defaultReasoningEffort`, `inputModalities`, `nextCursor` |
| Sessions | `thread/start`, `resume`, `fork`, `list`, `read`, `turn/start`, `turn/interrupt`, `turn/steer` | thread and turn records |
| Approvals | `item/commandExecution/requestApproval`, `item/fileChange/requestApproval`, `item/permissions/requestApproval` | reply with a decision |
| MCP, skills, images | `mcpServerStatus/list`, `skills/list`, `image` and `localImage` input | |

- Label a window by `windowDurationMins`; do not assume `primary` is 5 hours and `secondary` is weekly.
- A missing value in the push notification does not clear the old one. `ordinaryUsageAllowed: null` means unknown.

## Gaps in our code
1. `codex.rs` drops email and plan from `account/read`.
2. `codex.rs` reads only the first page of `model/list` (`nextCursor` ignored).
3. `codex.rs` never answers server requests, so a turn that asks for one can hang until the time limit.
4. `claude.rs` ignores `rate_limit_event` during a run.
5. No Codex limits are shown.

Claude's model list and limits are built (M09 part, 2026-12-14).

## Reuse (references/)

| Source | Licence | Take | For |
|---|---|---|---|
| emdash `packages/plugins/src/agents/impl/codex/usage.ts` `probeCodexUsage` | Apache-2.0 | port | Codex plan and limits |
| claudexor `packages/harness-codex/src/quota.ts` | MIT | port the malformed data checks | Codex limits |
| cezar `codex-model-catalog.ts` `discoverCodexModels` | MIT | port | paged model list |
| cezar `claude-model-catalog.ts` `discoverClaudeModels` | MIT | port | `list_models` |
| cezar `claude-usage-status.ts`, `usage-windows.ts` | MIT | adapt | stream limits and context |
| agent-deck `internal/quota/model.go` | MIT | port | one window model for both providers |

Do not take: any code that reads `.credentials.json`, `auth.json` or the keychain and calls private web endpoints (claudexor `claude-oauth-*`, happier `connectedServices/*`, opencode `openai.ts`, cezar `account-identity.ts`).

## Policy limits
- Anthropic's legal page says third party products should not use subscription sign-in on users' behalf; a person signing in to the unmodified Claude Code binary with their own account is the carve-out. Source: https://code.claude.com/docs/en/legal-and-compliance.md
- OpenAI's terms forbid circumventing rate limits. No automatic account switching. Source: https://openai.com/policies/terms-of-use/
- Get legal confirmation before the app is distributed. This is not legal advice.

## Open questions
1. Answered 2026-12-14: the owner approved `get_usage` and `list_models`, shown as unknown when they fail.
2. One live run is needed to record a real `rate_limit_event` for a fixture.
3. Seen 2026-12-15: `get_usage` can answer with `rate_limits: null` while `rate_limits_available` is true. The app then shows the limits as unknown.
4. Seen 2026-12-15: a Codex turn refused for billing completes as failed with the reason in `turn.error.message`, which the app now shows.

## Native capability preservation

The permanent requirement in [Feature parity](FEATURE_PARITY.md#permanent-native-capability-requirement) applies to all three runtimes. Prefer native discovery within the chosen account and project. Keep credentials in their provider-owned scope and qualify activation under M14. Inventory or configuration visibility does not grant permission.

