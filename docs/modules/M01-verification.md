# M01 verification

[M01 Rust core and process supervision](M01-core.md). The design and the numbered problems are in [M01 baseline, problems and reference inspection](M01-reference.md).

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
2. Provider adapters start all in-scope processes through the shared supervisor.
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

## Windows MVP 1 closeout

Rechecked on Windows 11 on 2026-12-16.

| Criterion | Evidence |
|---|---|
| 1. Process integration | `cargo test --locked --test process` passed all 14 tests. Forced exit of the supervising process ended the Windows job. Codex and Claude fixtures each rejected an oversized frame. |
| 2. Shared supervision | Codex and Claude turns and account checks use `process::start`. The sign-in exception is in M32. |
| 3. Stop | The dedicated test stopped a running child and grandchild within two seconds. A concurrent run kept working. |
| 4. Streaming and lifecycle | A helper sent markers on both streams while waiting for input, then returned the requested exit status. The start-failure test distinguishes a program that never ran. Failure details discard clipped lines and stay within 16 KiB as UTF-8. A successful protocol exchange returns a cleanup error if Stop fails. |
| 5. Build checks | Rust formatting, core and Tauri Clippy, the locked Rust suite, the desktop production build and the desktop task check passed. |
| 6. Reuse record | [THIRD_PARTY.md](../../THIRD_PARTY.md) records `process-wrap` 11.1.0. |

The signed-in provider and desktop evidence above comes from 2026-12-15. The 2026-12-16 checks used local processes and fixtures.

## Remaining
- Unix uses a process group, so a child survives if the app is killed. Windows is the only release target.
- The credential filter matches common words. It reduces exposure and is not a guarantee.
