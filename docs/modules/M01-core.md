# M01 Rust core and process supervision

Status: **live-qualified on Windows 11 with Claude Code and Codex.** Approved and built 2026-12-14. Release: MVP 1, milestone 1.

## Purpose
Run provider and tool processes so that every run can be started, watched, stopped and accounted for, and nothing is left running afterwards.

## Scope
**Included.** Starting a process from an absolute path with an argument list, working folder and environment changes; sending input; reading output with size limits; streaming both output streams; exit status; time limits; cancel; killing the whole process tree; typed run states and errors; several runs at once.

**Used by.** Provider adapters, approved command and test execution (M14), Git (M17), runtime discovery (M32).

**Excluded.** Deciding what may run (M14), provider protocols (M04, M05, M06), finding executables (M32), storing runs (M31), recovery after restart (M26), permissions (M14), the person's interactive terminal (M18), the visible sign-in window (M32).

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

## Design
One file, `src/process.rs`. No new crate in the workspace.

```rust
Spec::new(program, cwd).args(..).env(name, value)
start(&spec) -> io::Result<Supervised>   // an error means the process never ran
Supervised::stdin() stdout() stderr() wait() stop()
Supervised::finish(label, limit, work)   // time limit around work, kills the tree, adds the error tail
error_tail(stream) -> String             // last 16 KiB, credential-looking lines removed
```

- Dropping a `Supervised`, or the future from `finish`, kills the whole tree. Stop in the app does the latter.
- `limit` covers all of the work, including writing input. Turns get 30 minutes, status checks 15 and 20 seconds.
- M26 relies on the start error: a run that started and has no confirmed result is uncertain and is never resent.
- Command working folder is `cwd`; M14 checks it before calling.
- Error text is bounded, kept in memory, shown under Technical details and never written to a log.
- The sign-in window is not supervised on purpose. It is a visible console the person types in.

## Interface requirements
No new screen in M01. Existing Stop, "Stopped" and Technical details use the new states. Command output screens belong to M14.

## Security
- `program` must be absolute. Arguments are a list and no shell is used.
- Child environment changes are explicit. Provider override variables stay refused by the adapters.
- A Job Object stops runaway processes. It is not a sandbox and does not restrict files or network.

## Test plan
| Test | Kind |
|---|---|
| Cancel kills a child and its grandchild | Integration, real processes |
| Time limit does the same, including when input is never read | Integration |
| Killing the parent process kills the child tree | Integration |
| Output over the line limit is refused; the kept error tail is bounded | Unit |
| Exit status, both streams and working folder reach the caller | Integration |
| A program that cannot start is reported as never started | Integration |
| Arguments with spaces and quotes arrive unchanged | Integration |
| Existing Codex and Claude fixture tests still pass | Regression |
| Stop a real signed-in run and check no process remains | Live, needs M04 or M05 sign-in |

Tests use a small helper program built with the project, so no provider or network is needed.

## Acceptance criteria
1. All integration tests above pass on Windows 11.
2. No provider adapter spawns a process itself.
3. Stop returns within 2 seconds and leaves no process from the run.
4. Callers receive command output as it arrives, the exit status, and whether the process ever started.
5. `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test --locked` pass.
6. `THIRD_PARTY.md` records the dependency and anything copied.

The live tests qualify the provider adapters separately from the real-process integration tests.

## Result
- `cargo test --locked --test process`: 11 passed on Windows 11 with real processes. A control test shows that killing only the direct child leaves the grandchild running.
- Covered: stop, isolation between concurrent runs, drop, abandoned exchange, time limit with unread input, parent process killed, arguments, folder, streams, exit status, bounded and filtered error tail, never-started error.
- Problems 1 to 7 above are fixed. Problem 5 is fixed for failed exchanges.
- Criterion 2 holds for provider adapters. Criteria 1, 3, 4, 5, 6 pass.

- Claude Code live, 2026-12-15. `cargo test --locked --test live_claude -- --ignored` verified a file read, streamed answer, resumed follow-up and Stop. The adapter process was observed during the run and was gone at the two-second check.
- Codex live, 2026-12-15. `cargo test --locked --test live_codex_stop -- --ignored --nocapture` verified an exact reply, observed a second turn streaming, and confirmed that the observed process tree was gone 288 ms after cancellation.
- Desktop, 2026-12-15. Codex returned the complete library listing in native Tauri. A separate live turn streamed text, Stop returned the composer to Send, the database recorded cancellation, and the observed provider processes exited. The owner confirmed Claude Code Stop in the desktop app.

## Remaining
- Unix uses a process group, so a child survives if the app is killed. Windows is the only release target.
- The credential filter matches common words. It reduces exposure and is not a guarantee.
