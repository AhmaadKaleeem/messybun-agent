# System design

```
React + Tauri UI -> Tauri commands -> Rust Intelligence Engine -> provider adapters -> native CLIs
                                               |
                                               +-> SQLite conversation, session and execution history
                                               +-> account profiles (names and config directories only)
```

## Implemented boundaries
- `src/codex.rs`: Codex App Server over stdio, read-only sandbox, account profile through `CODEX_HOME`.
- `src/claude.rs`: Claude Code print mode with stream-json, read-only tool list, account profile through `CLAUDE_CONFIG_DIR`.
- `src/accounts.rs`: account profiles and their config directories.
- `src/store.rs`: SQLite run history, provider-independent conversation identity, account-bound native resume and deterministic projection of intervening evidence.
- `desktop/src-tauri`: thin commands, cancellation, streaming channel.

One conversation can have several native sessions. In the current slice, the latest completed run for a compatible target serves as its synchronization point. Rust assembles recent evidence and admits the next run; adapters keep credentials and provider protocols native. The conversation stays pinned to its project until environment reconciliation is implemented. Model reasoning is supplied by authorized agents as needed. Routing, parallel worktrees and remote access are later layers on the same records.

Future lifecycle: Created, Queued, Running, AwaitingApproval, Completed, Failed, Interrupted, Recovering, Cancelled.
