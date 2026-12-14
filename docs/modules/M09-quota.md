# M09 Limits and account information

The Accounts page reads usage from both providers. The sidebar shows the most-used reported window for each account.

See the [Codex usage research](../research/codex-usage.md) for the official protocol, reference implementations, and open acceptance gaps.

## Scope
- Ask the installed Claude CLI, without a prompt, for `list_models` and `get_usage` over `--input-format stream-json`.
- Ask the signed-in Codex App Server for `account/rateLimits/read` without starting a model turn. Use the Codex bucket when available and the legacy snapshot otherwise.
- Show the model list with each model's effort levels, the plan, and each usage window with its reset time.
- The app never reads a token or credential file.

Out of scope: live limit notifications during a run and switching accounts.

## Rules
- A missing or changed field shows as unknown. The Claude requests are undocumented.
- When the model list cannot be read, the picker keeps the four names from `claude --help`.

## Acceptance
1. A recorded reply yields the plan, the current models with efforts, and both windows.
2. A failed or partial reply yields empty lists, not an error or a made up number.
3. An API key or endpoint override refuses the query, as it refuses a run.
4. The Accounts page and sidebar use provider-reported windows for each signed-in subscription account.

Codex fixtures cover the usage call, preferred bucket, reset-time conversion, and signed-out behavior. Live desktop verification is pending.
