# M07 Multiple account management

Release: MVP 1, milestone 2. Status is in [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md).

## Done
Add, pick, rename and remove an account; check its sign in; see the runtime version. A follow-up stays on the provider session only for the same account (M11).

Removing asks first, because it deletes the profile folder with the sign in and history the provider kept there. Chats in Messy Bun stay. The CLI's default account cannot be removed. Removal is refused while that account is answering, and its session IDs are dropped.

## Security
The app stores the account name and its config directory only. The name is validated before any path is built.

## Tests
`tests/store.rs` (refused while running, sessions dropped). Screen check of Remove and Keep it on 2026-12-14 with a mocked backend.

## Remaining
Live: two signed-in accounts answer in turn without sharing sign in or history. Needs sign in.

## Selection
Manual. Automatic switching stays disabled.

## Sign in inside the app (2026-12-15)
No command window opens. The provider's own program does the sign in and stores the credentials in the account's own folder. The password is typed on the provider's page.

- Codex: App Server `account/login/start`, then `account/login/completed`. The app opens the page, only on `https://auth.openai.com`.
- Claude Code: `claude auth login`, the published command, run with no window. Claude Code opens Anthropic's page itself. The app reads no address, code or token from it. If no page opens, the person runs the same command in a terminal.
- One sign in at a time. Cancel, or ten minutes, ends the provider process.
- Codex waits on port 1455 and cancels a sign in already waiting there.

## Anthropic's terms (checked 2026-12-15)
Source: https://code.claude.com/docs/en/legal-and-compliance

| Condition | State |
|---|---|
| Claude Code unmodified and installed as published | Met. Installed by the person or through winget |
| No built in authentication method removed or restricted | The app no longer refuses API keys or cloud providers. One gap: read-only turns use `--restricted`, which ignores settings files, so an `apiKeyHelper` or key set only there is not used |
| Each person signs in with their own account and is billed directly | Met |
| No collecting or passing on Claude.ai credentials | Met. Sign in completes in Anthropic's own flow |
| No Claude or Anthropic names or logos as our own | Met |
| Agreeing to the Commercial Terms to run Claude Code in a product | **Open. The owner must do this before a public release** |

Evidence: `tests/sign_in.rs` (fixtures), `tests/live_sign_in.rs` (`claude auth login` waits with an empty profile). Codex start and cancel were probed live with an empty profile. No sign in has been completed through the new view.
