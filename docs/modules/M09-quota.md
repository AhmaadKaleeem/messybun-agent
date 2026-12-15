# M09 Limits and account information

The Accounts page reads usage from both providers. The sidebar shows the window with the highest use that the provider reports for each account.

The [Codex usage research](../research/codex-usage.md) gives the official protocol, the reference implementations and the open acceptance gaps.

## Scope
- Ask the installed Claude CLI for `list_models` and `get_usage` over `--input-format stream-json`. Send no prompt.
- Ask the Codex App Server of the signed-in account for `account/rateLimits/read`. This does not start a model turn. Use the Codex bucket when it exists. Otherwise use the legacy snapshot.
- Show the model list with the effort levels of each model. Show the plan. Show each usage window with its reset time.
- The app never reads a token file or a credential file.

Out of scope: live limit notices during a run, and switching accounts.

## Rules
- Show a missing or changed field as unknown. The Claude requests are not documented.
- If the model list cannot be read, the picker keeps the four names from `claude --help`.

## Acceptance
1. A recorded reply gives the plan, the current models with their efforts, and both windows.
2. A failed or partial reply gives empty lists. It gives no error and no invented number.
3. An API key or an endpoint override refuses the query, as it refuses a run.
4. The Accounts page and the sidebar use the windows that the provider reports for each signed-in subscription account.

Codex fixtures cover the usage call, the preferred bucket, the conversion of reset times and the signed-out case. Live desktop verification is pending.
