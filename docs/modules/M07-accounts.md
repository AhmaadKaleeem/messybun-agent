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
