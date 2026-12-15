# M24 Conversation handoffs

MVP 1 supports manual changes of provider, account, model and effort inside one visible conversation. Rust selects the compatible native session and sends the relevant context. A change of permission mode or a change to a compatible environment needs policy validation and context reconciliation. The first slice keeps the project boundary and the read-only boundary that exist today. On a switch, it never starts an extra turn. It never retries a failed run by itself. It never uses an account switch to avoid a usage limit.

MVP 2 adds automatic routing, coordinated delegation, advanced context selection and parallel handoffs through M19 to M23. The engine uses fixed Rust code. It calls an eligible configured agent only for reasoning. It needs no separate paid coordination model.

## Acceptance
Use a real Fixious task or a real Todow task.
1. Ask Claude Code to investigate.
2. Switch to Codex in the same conversation to implement. Approve and run the tests.
3. Return to Claude for review.
4. Continue without restating the objective.

Verify these points.
- The selected account owns each native handle.
- The returning provider receives the relevant work from between its turns.
- A switch cannot widen permissions.

Then inspect the diff, test restore and make a local commit. Reopen the app and continue the same conversation.

The [continuity research](../research/conversation-continuity.md) records the earlier prototype, the source locations, the license limits and the reuse decisions.

## Adapter check
An opt-in check runs a real Claude, Codex, Claude sequence of turns in one stored conversation. It closes and reopens SQLite. It checks that the last reply combines two markers. One marker exists only in the native session of Claude. The other comes from the Codex turn between them. Run `cargo test --locked --test live_continuity -- --ignored` with both native accounts signed in. This check is separate from the full desktop coding walkthrough above.
