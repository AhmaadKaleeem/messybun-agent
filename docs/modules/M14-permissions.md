# M14 Permissions and approvals

Status is in [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md).

## First slice prototype

This first control, since removed, requested a Git version check. The decision shows the fixed command, associated project, and actual working folder. Approve runs it once. Deny closes the request. The view streams output, offers Stop, and shows the exit status. The project audit survives restart.

- The renderer can request the built-in diagnostic only. It supplies no executable, arguments, environment, or working folder. Rust resolves an installed Git executable and records the exact absolute path and app-owned working folder.
- Approval claims one pending record before process creation. A denied, consumed, missing, or expired request cannot spawn a process. Database failure blocks launch.
- Restart expires pending approvals and marks running commands interrupted. Neither state causes a redispatch.
- Execution uses M01 supervision. Fixed argv avoids shell interpretation, and the app data working folder avoids project Git configuration for this diagnostic. Providers keep their existing read-only policies.
- The audit stores the associated project, executable, working folder, decision dates and outcome. Command output is bounded and stays in the current view.

## Verification

1. A real diagnostic runs on approval only. Denial, a second click, and an expired request cannot run it.
2. The audit persists across restart and records cancellation and exit status.
3. The desktop approval view can be operated by keyboard, and approval shows what will run before dispatch.
4. Rust formatting, Clippy, tests, and the desktop build pass.

## Typed commands, built 2026-12-15

The person types a command in the Commands box, sees the exact line and what it may touch, and chooses Run or Don't run.

- One decision per stored request. What was stored is what runs. A restart expires a request that was not decided and marks a running one interrupted; neither is run again.
- A checkpoint is saved first. If it cannot be saved, nothing runs. A drive or the home folder is refused for the same reason.
- The line runs in `cmd` inside Codex's Windows sandbox, `elevated` mode, `:workspace` profile, both forced on the command line. It reaches `cmd` through an environment variable, so quotes are not rewritten on the way.
- Stop ends the command and every program it started. Output is shown in the window only, cut at 1 MB.
- If Codex's protected mode has not been set up (no `setup_marker.json` in the Codex folder), the command is refused with instructions, so no Windows administrator question appears unasked.

### What was tested
On Windows 11 with Codex 0.177.4. `tests/live_commands.rs` (run with `--ignored`) checks that a write outside the folder is denied, the network is unreachable with the proxy settings cleared, the exit code and quotes come through, and Stop ends a child program before it writes, with a control run showing it would have written. By hand: junction, registry, task scheduler query and WMI process start were refused; `cargo test`, `npm test`, `node` and `git status` worked.

The `unelevated` mode was rejected: it blocked writes but not the network.

### Limits
- Files elsewhere on the computer can be read. The window says so.
- Temporary folders are writable.
- The sandbox adds a permission entry for itself on the project folder.
- No internet, so installing packages does not work.
- `%NAME%` inside a typed line stays as written. Output in other alphabets can show wrong characters.
- A line that looks like it holds a password or key is refused, which can also refuse an innocent line containing a word such as "token".
- A project whose build needs to write outside its folder or temporary folders will fail.
- Depends on Codex being installed, also for people who only use Claude Code.

## Direct edits by Claude Code, built 2026-12-15

The person picks "changes files itself" beside the model. It is off by default, applies to one folder and account, and is forgotten when the app closes. A line under the box says what it means.

- The core refuses the turn for any other provider. Codex refuses it again in its own transport.
- A checkpoint is saved first. If it cannot be saved, Claude Code is not started.
- Flags: `--restricted --tools Read,Glob,Grep,Edit,Write --strict-mcp-config --permission-mode acceptEdits`, plus a deny rule for every name a checkpoint does not keep because it may hold a secret. No tool can run a program.
- Such a turn is stored as one that may write, so after a crash it shows as uncertain and is never sent again. It does not share a provider session with read only turns.
- Afterwards, also after Stop or a failure, the app lists the files that differ from the checkpoint. History compares and puts them back.

### What was tested
Claude Code 2.1.334 on Windows 11. `tests/live_edits.rs` (run with `--ignored`) runs a real turn: writes inside the folder worked; writes outside it, through a junction, into `.git` (also as `.GIT` and `GIT~1`), `.claude`, `.mcp.json`, `.vscode`, `.husky` and to secret files were refused. A throwaway probe also refused `.git.`, `.git `, `::$INDEX_ALLOCATION`, `\\?\` and UNC paths.

### Limits
- Claude Code enforces these, not Windows. A new version could behave differently, so run the live test after updating it.
- Files your Git ignores, and files over 10 MB, are not in a checkpoint. A change to one cannot be undone.
- Project files that run later, such as `package.json` or a build script, can be changed. Review them before running anything outside the app.
- Hard links were not tested.
- The list of changed files includes changes made by anyone while the turn ran.

## Later slices

Approvals that a provider asks for in the middle of a turn, "always allow" rules per project (matching folder, program and every argument), and direct edits by Codex. The hostile prompt criterion stays open until provider requests are covered.

The current Codex read only transport declines command and file approval requests after turn admission and stops on unsupported requests. Requests received before a turn is ready stop the exchange. The app sends no native accept response. Claudexor's approval handlers separate read only refusal from approvals that can bypass the sandbox. Its implementation is reference material, with no source copied.

The provider path in the ledger binds one decision to the active run, project, program, working directory and exact arguments.

## Reference inspection

Reuse the M01 process supervisor and M31 SQLite migrations. The M16 implementation uses app-owned Git state because repository configuration can have side effects. Claudexor and Happier inform later provider-protocol decisions. This slice copies no reference code.
