# M07 Multiple account management

Release: MVP 1, milestone 2. [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md) gives the status.

## Done
The person can add, pick, rename and remove an account. The person can check its sign-in and see the version of the runtime. A follow-up stays on the provider session only for the same account (M11).

Remove asks first. It deletes the profile folder with the sign-in and the history that the provider kept there. Chats in Messy Bun stay. The app cannot remove the default account of the CLI. The app refuses a removal while that account is answering. It drops the session IDs of the account.

## Security
The app stores only the account name and its config directory. It checks the name before it builds any path.

## Tests
`tests/store.rs` covers the refusal while a run is active and the dropped sessions. On 2026-12-14 the Remove and Keep it screen ran with a mocked backend.

## Remaining
Live check: two signed-in accounts answer in turn. They do not share a sign-in or a history. This needs a sign-in.

## Order, group and limits (2026-12-17)
Each account can have an order number, a group name, a list of folders and a list of models. The person sets them under "Order and limits" on the Accounts page. The choice stays manual.

- A higher order number comes first in the account lists. The default is 0.
- An empty folder list or model list means no limit.
- A run is refused before it starts when the account is not allowed in that folder, or not allowed to use the named model. The message names the account and says where to change the limit. A run with no named model uses the provider's default and the model limit does not apply.
- Removing an account deletes its rules.
- Folder limits compare the saved folder path exactly. A folder saved under a different spelling of the same path does not match.

A group is a label for now. Nothing uses it yet.

## Turn an account off in one folder (2026-12-18)
The Setup tab of a folder lists every account with an On or Off switch. Setup opens in every folder, trusted or not. Only the switches show in a folder that is not trusted.

- Off refuses a new run by that account in that folder. The message says the account is turned off and where to turn it on. Other folders and other accounts do not change.
- The choice is saved in the table `account_off` and stays after a restart. Turning the account On deletes the row.
- A chat is never locked. When the account of a chat is off, the picker moves to an account that is On, the same service first. The picker shows the off account as disabled with "off in this folder".
- When every account is off, the screen says so and points to Setup.
- Removing an account turns it On again in every folder.
- A folder switch is independent of the folder list under "Order and limits". Both must allow the account.

Tests: `tests/store.rs` covers off, on, other folder, other account, restart and account removal. Built app, 2026-12-18: Setup opened in a folder that was not trusted, Claude Code switched Off, the picker disabled it and moved to Codex, the switch stayed after a restart, and On restored it.

Not checked: a real run refused by the store while the picker was bypassed. The store test covers that refusal.

Evidence: `tests/store.rs` covers saving across a restart, both refusals, the open default and removal. In the built app the limits saved from the screen and a run with a model outside the limit was refused.

## Selection
Selection is manual. Automatic switching stays disabled.

## Sign in inside the app (2026-12-15)
No command window opens. The program of the provider does the sign-in. It stores the credentials in the own folder of the account. The person types the password on the page of the provider.

- **Codex:** The app calls App Server `account/login/start` and then waits for `account/login/completed`. The app opens the page only on `https://auth.openai.com`.
- **Claude Code:** The app runs `claude auth login`, the published command, with no window. Claude Code opens the page of Anthropic by itself. The app reads no address, no code and no token from it. If no page opens, the person runs the same command in a terminal.
- Only one sign-in runs at a time. A cancel, or ten minutes, ends the provider process.
- Codex waits on port 1455. It cancels a sign-in that already waits there.

## Anthropic's terms (checked 2026-12-15)
Source: https://code.claude.com/docs/en/legal-and-compliance

| Condition | State |
|---|---|
| Claude Code is not changed and is installed as published | Met. The person installs it, or winget installs it |
| The app removes or limits no built-in authentication method | The app no longer refuses API keys or cloud providers. One gap remains. Read-only turns use `--restricted`, which ignores settings files. An `apiKeyHelper` or a key that exists only there is not used |
| Each person signs in with their own account and pays directly | Met |
| The app does not collect or pass on Claude.ai credentials | Met. The sign-in ends in the own flow of Anthropic |
| The app does not use Claude or Anthropic names or logos as its own | Met |
| The person agrees to the Commercial Terms to run Claude Code in a product | **Open. The owner must do this before a public release** |

Evidence: `tests/sign_in.rs` (fixtures) and `tests/live_sign_in.rs` (`claude auth login` waits with an empty profile). Codex start and cancel were tested live with an empty profile. On 2026-12-16 both sign-in starts passed again on a real computer. No sign-in was completed through the new view.
