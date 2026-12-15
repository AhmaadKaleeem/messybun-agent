# M10 Unified conversations

Release: MVP 1, milestone 2. Status is in [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md).

## MVP 1 contract

Messy Bun owns one persistent conversation and transcript across native providers. Each run records its provider, account, model, reasoning effort, project and execution state. Manual target changes keep the same chat and history. The native handle and context projection are covered by M11, M23 and M24.

## Done
Files read, searches and commands appear as steps on each turn, live and after restart. Claude `tool_use` blocks and Codex `item/started` items become short step labels, with credential-looking text removed. Codex reports one command activity label per turn. Codex messages marked as commentary are omitted from the answer. Steps are stored in `runs.steps` (schema version 2).

## Remaining
- Live check that real runs report their steps. Needs sign in.
- Richer events (results, approvals) arrive with M14.
- Links stay plain text.

## Tests
`tests/claude_stream.rs`, `tests/codex_readiness.rs`, `tests/store.rs`.

## Reuse
Protocol field names follow the providers' own output. No source copied.

## Live qualification 2026-12-14
`cargo test --test live_claude -- --ignored` with Claude Code 2.1.334, Pro sign in, model haiku, default account. A real run reported "Reading menu.txt". Codex steps and command lines are not seen live.
Run through the core adapter, not through the app window.
