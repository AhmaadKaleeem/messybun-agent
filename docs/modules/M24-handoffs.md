# M24 Conversation handoffs

MVP 1 supports manual provider, account, model and effort changes within one visible conversation. Rust selects the compatible native session and sends the relevant context. Changing permission modes or compatible environments requires policy validation and context reconciliation. The first slice keeps the existing project and read-only boundaries. It never dispatches an extra turn on a switch, retries a failed run automatically, or uses account switching to evade usage restrictions.

MVP 2 adds automatic routing, coordinated delegation, advanced context selection and parallel handoffs through M19–M23. The engine uses deterministic Rust and calls an eligible configured agent only for reasoning. No separate paid coordination model is required.

Acceptance: In a real Fixious or Todow task, ask Claude Code to investigate, switch to Codex in the same conversation to implement, approve and run the tests, then return to Claude for review. Continue without restating the objective. Verify the selected account owns each native handle, the returning provider receives relevant intervening work, and switching cannot broaden permissions. Inspect the diff, exercise restore, make a local commit, then reopen the app and continue the same conversation.

The [continuity research](../research/conversation-continuity.md) records the earlier prototype, source locations, license boundaries and reuse decisions.

An opt-in adapter check runs a real Claude → Codex → Claude turn sequence in one stored conversation, closes and reopens SQLite, and checks that the last reply combines a marker available only in Claude's native session with a second marker from the intervening Codex turn. Run `cargo test --locked --test live_continuity -- --ignored` with both native accounts signed in. This is separate from the full desktop coding walkthrough above.
