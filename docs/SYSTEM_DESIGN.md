# System design

```
React + Tauri UI -> Tauri commands -> Rust Intelligence Engine -> provider adapters -> native CLIs
                                               |
                                               +-> SQLite conversation, session and execution history
                                               +-> account profiles (names and config directories only)
```

## Implemented boundaries
- `src/codex.rs` runs the Codex App Server over stdio. It uses a read-only sandbox. The account profile comes through `CODEX_HOME`.
- `src/claude.rs` runs Claude Code in print mode with stream-json. It uses a read-only tool list. The account profile comes through `CLAUDE_CONFIG_DIR`.
- `src/accounts.rs` holds the account profiles and their config directories.
- `src/store.rs` holds the SQLite run history. It also holds the conversation identity that does not depend on the provider, the native resume that is bound to an account, and the fixed projection of the evidence between turns.
- `desktop/src-tauri` holds thin commands, cancellation and the streaming channel.

One conversation can have several native sessions. In the current slice, the latest completed run for a compatible target is the synchronization point. Rust collects recent evidence and admits the next run. The adapters keep credentials and provider protocols native. The conversation stays pinned to its project until environment reconciliation exists. Authorized agents supply the model reasoning when it is needed. Routing, parallel worktrees and remote access are later layers on the same records.

Future lifecycle: Created, Queued, Running, AwaitingApproval, Completed, Failed, Interrupted, Recovering, Cancelled.
