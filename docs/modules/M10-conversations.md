# M10 Unified conversations

Release: MVP 1, milestone 2. [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md) gives the status.

## MVP 1 contract

Messy Bun owns one lasting conversation and one transcript across the native providers. Each run records its provider, account, model, reasoning effort, project and execution state. A manual change of target keeps the same chat and the same history. M11, M23 and M24 cover the native handle and the context projection.

## Done
Each turn shows the files read, the searches and the commands as steps. They appear live and after a restart. A Claude `tool_use` block or a Codex `item/started` item becomes a short step label. Text that looks like a credential is removed. Codex reports one command label for each turn. The answer leaves out Codex messages that are marked as commentary. The app stores steps in `runs.steps` (schema version 2).

## Remaining
- Live check that real runs report their steps. This needs a sign-in.
- Richer events (results, approvals) come with M14.
- Links stay plain text.

## Tests
`tests/claude_stream.rs`, `tests/codex_readiness.rs`, `tests/store.rs`.

## Reuse
Protocol field names follow the output of the providers. No source was copied.

## Live qualification 2026-12-14
Command: `cargo test --test live_claude -- --ignored`. Setup: Claude Code 2.1.334, Pro sign-in, model haiku, default account. A real run reported "Reading menu.txt". The run used the core adapter and not the app window. Codex steps and command lines are not seen live.
