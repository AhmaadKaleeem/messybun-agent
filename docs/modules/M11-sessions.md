# M11 Persistent sessions and resume

Release: MVP 1, milestone 2. Status is in [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md).

## Scope
Messy Bun owns the visible conversation. The latest confirmed completed run for the selected provider and account in the same project and permission mode is its native session and synchronization point. Claude gets `--resume <id>`, Codex gets `thread/resume`. Intervening turns are passed as bounded context. A different account starts or resumes its own session. Failure or interruption on the same session branch makes that handle ineligible for the next attempt. No failed native turn is retried automatically.

## Security
The session ID is bound to conversation, provider, account, project and the current permission mode. It must be plain letters, digits, `-` or `_`. A resumed session gets the same read-only limits as a new one. Account removal invalidates its handles. Compatible environment switching requires reconciliation before dispatch.

## Tests
`tests/store.rs` (which turn may be resumed), `tests/codex_readiness.rs` (`thread/resume` request). Claude CLI 2.1.334 accepted `--resume` with the restricted flags.

## Remaining
Codex live check.

## Live qualification 2026-12-14
`cargo test --test live_claude -- --ignored` with Claude Code 2.1.334, Pro sign in, model haiku, default account. A follow-up resumed the provider session from a reopened database, with the source file deleted, and answered correctly.
Run through the core adapter, not through the app window.
