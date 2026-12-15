# M01 Rust core and process supervision

Release: MVP 1, milestone 1. Status is in [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md).

## Purpose
Run provider and tool processes so that every run can be started, watched, stopped and accounted for, and nothing is left running afterwards.

## Scope
**Included.** Starting a process from an absolute path with an argument list, working folder and environment changes; sending input; reading output with size limits; streaming both output streams; exit status; time limits; cancel; killing the whole process tree; typed run states and errors; several runs at once.

**Used by.** Provider adapters, approved command and test execution (M14), Git (M17), runtime discovery (M32).

**Excluded.** Deciding what may run (M14), provider protocols (M04, M05, M06), finding executables (M32), storing runs (M31), recovery after restart (M26), permissions (M14), the person's interactive terminal (M18), the visible sign-in window (M32).

## Related files

- [M01 baseline, problems and reference inspection](M01-reference.md) records the code before M01, the problems found and the reuse decisions.
- [M01 verification](M01-verification.md) holds the test plan, the acceptance criteria, the results and the open limits.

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
- Interactive sign-in belongs to M32. Claude's native login runs outside the job so the browser it opens can stay open.

## Interface requirements
No new screen in M01. Existing Stop, "Stopped" and Technical details use the new states. Command output screens belong to M14.

## Security
- `program` must be absolute. The supervisor passes an argument list without building a shell command. Windows handles batch executables through its command interpreter.
- Child environment changes are explicit. Provider override variables stay refused by the adapters.
- A Job Object stops runaway processes. It is not a sandbox and does not restrict files or network.
