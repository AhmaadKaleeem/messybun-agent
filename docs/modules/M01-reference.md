# M01 baseline, problems and reference inspection

[M01 Rust core and process supervision](M01-core.md)

## Baseline before M01
| Where | What works |
|---|---|
| `src/codex.rs` | Spawns App Server, 8 MiB line limit, 15 s, 20 s and 300 s time limits, kills the child |
| `src/claude.rs` | Spawns print mode, prompt over standard input, 8 MiB line limit, 300 s limit, hidden window |
| `desktop/src-tauri/src/main.rs` | Cancel by task ID, one run per ID, validated model and effort |
| `tests/` | Protocol parsing with recorded input. **No test starts or kills a process** |

## Problems found before M01
None of these was reproduced by running it.

1. Stop and time limit end only the direct child. Programs it started can survive.
2. Closing the app during a run does not run the drop handlers, so the child can be left running.
3. Claude's prompt is written before the time limit starts, so a child that stops reading input would hang the run with no limit.
4. Codex is started without the hidden window flag and may flash a console window.
5. The error stream is discarded, so failures lose their reason.
6. The 300 second limit is fixed and ends long work.
7. Spawn, limit and cleanup code is written twice.

## Reference inspection
| Candidate | What it does | Decision |
|---|---|---|
| `process-wrap` crate 11.1.0 (Apache-2.0 OR MIT) | Wraps a Tokio command in a Windows Job Object or a Unix process group | **Dependency.** Solves problems 1 and, with kill on close, 2 |
| `tokio` (already used) | Spawn, pipes, timers | Keep |
| `claudexor/packages/core/src/process-tree.ts`, `process-group.ts` (MIT, TypeScript) | Tree kill using `taskkill /T /F`; its comment says Job Objects were declined because Node needs a native add-on | Not used. Rust gets Job Objects from the crate |
| `emdash/packages/core/src/primitives/exec/node/process-tree-terminator.ts` (Apache-2.0) | `taskkill` with an argument list, graceful then forced | Not used. Its ideas on waiting and escalation inform the tests |
| `happier/apps/cli/src/agent/runtime/process/killProcessTree.ts` (MIT) | 29 lines over a script and `ps-list` | Not used |
| `opencode/packages/cli-rs/crates/util/src/win.rs` (MIT, Rust) | `process_alive`, `terminate` and other Windows calls, one process at a time | **Copy candidate** for `process_alive` in tests only |

A bridge to the Node implementations is rejected: supervision is core, and it would add a second runtime to kill the first one's children.

`process-wrap` behaviour was taken from its published description and feature list. The first implementation step is a test that proves tree kill and kill on close on this computer. If it fails, the fallback is direct Job Object calls through the `windows` crate.
