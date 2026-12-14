# M07 Multiple account management

Status: **fixture-tested.** MVP 1, milestone 2.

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
No command window opens. The app asks the provider's own program for its sign in page, opens that page in the person's browser and waits. The password is typed on the provider's page. The provider's program stores the credentials in the account's own folder.

- Codex: App Server `account/login/start`, then `account/login/completed`. Documented in the protocol schema of the installed version.
- Claude Code: stream-json control requests `claude_authenticate` and `claude_oauth_wait_for_completion`. Anthropic's editor extension uses them. They are not a documented interface and can change with an update.
- Only https pages on `auth.openai.com`, `claude.com` and `claude.ai` are opened.
- One sign in at a time. Cancel, or ten minutes, ends the provider process.
- Codex waits on port 1455 and cancels a sign in already waiting there.

Evidence: `tests/sign_in.rs` (fixtures), `tests/live_sign_in.rs` (Claude Code reached its sign in page with an empty profile). Codex start and cancel were probed live with an empty profile. No sign in has been completed through the new view.

Open before a public release: Anthropic restricts third party products from offering Claude sign in without approval.
