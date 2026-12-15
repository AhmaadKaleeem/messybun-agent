# Reused code and assets

| Source | Revision | Files | License | Use |
| --- | --- | --- | --- | --- |
| [Happier](https://github.com/happier-dev/happier) | `925f6a19` | `apps/cli/src/backends/codex/appServer/client/createCodexAppServerClient.ts`, `apps/cli/src/backends/codex/appServer/runtime.ts`, `apps/cli/src/backends/codex/appServer/sessionControlsMetadata.ts`, `apps/cli/src/backends/codex/utils/permissionModePolicy.ts` | [MIT](licenses/happier-MIT.txt) | Adapted |
| [Cezar](https://github.com/open-mercato/cezar) | `25bab84` | `packages/cezar/src/core/claude-bin.ts`, `packages/cezar/src/core/claude-model-catalog.ts` | MIT | Approach followed, no code copied |
| [emdash](https://github.com/generalaction/emdash) | `5b29944` | `packages/plugins/src/agents/impl/claude/usage.ts` | Apache-2.0 | Approach followed, no code copied |
| IBM Plex Sans, from `@fontsource/ibm-plex-sans` | | Latin subset, weights 400, 500 and 600 | [SIL OFL 1.1](licenses/ibm-plex-sans-OFL.txt) | Unmodified |
| [process-wrap](https://crates.io/crates/process-wrap/11.1.0) | 11.1.0 | Tokio Job Object, process group, creation flags and kill-on-drop wrappers | MIT OR Apache-2.0 | Dependency for M01 process supervision |
| [rusqlite](https://crates.io/crates/rusqlite/0.37.0) | 0.37.0 | Rust SQLite bindings with bundled SQLite | MIT (bindings), public domain (SQLite) | Dependency for M31 persistent storage |
