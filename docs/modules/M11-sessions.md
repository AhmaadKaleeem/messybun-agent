# M11 Persistent sessions and resume

Release: MVP 1, milestone 2. [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md) gives the status.

## Scope
Messy Bun owns the visible conversation. The native session is the latest confirmed completed run for the selected provider and account, in the same project and permission mode. This run is also the synchronization point. Claude gets `--resume <id>`. Codex gets `thread/resume`. The turns in between go as bounded context. A different account starts its own session or resumes its own session. If a turn fails or stops on the same session branch, that handle cannot be used for the next try. The app never retries a failed native turn by itself.

## Security
The session ID is bound to the conversation, the provider, the account, the project and the current permission mode. It must contain only letters, digits, `-` or `_`. A resumed session has the same read-only limits as a new session. When you remove an account, its handles become invalid. A change to a compatible environment needs reconciliation before dispatch.

## Tests
- `tests/store.rs` checks which turn can resume.
- `tests/codex_readiness.rs` checks the `thread/resume` request.
- Claude CLI 2.1.334 accepted `--resume` with the restricted flags.

## Remaining
Live check with Codex.

## Live qualification 2026-12-14
Command: `cargo test --test live_claude -- --ignored`. Setup: Claude Code 2.1.334, Pro sign-in, model haiku, default account. A follow-up resumed the provider session from a reopened database. The source file was deleted. The answer was correct. The run used the core adapter and not the app window.
