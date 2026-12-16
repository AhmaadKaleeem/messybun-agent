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

## Related files

- [M14 native setup and provider approvals](M14-provider-approvals.md), decided 2026-12-17. The owner-selected level Never asks is the one exception to approval before a write or a run.
- [M14 typed commands](M14-commands.md), built 2026-12-15.
- [M14 direct edits by Claude Code](M14-direct-edits.md), built 2026-12-15.

## Later slices

Approvals that a provider asks for in the middle of a turn, "always allow" rules per project (matching folder, program and every argument), and direct edits by Codex. The hostile prompt criterion stays open until provider requests are covered.

The current Codex read only transport declines command and file approval requests after turn admission and stops on unsupported requests. Requests received before a turn is ready stop the exchange. The app sends no native accept response. Claudexor's approval handlers separate read only refusal from approvals that can bypass the sandbox. Its implementation is reference material, with no source copied.

The provider path in the ledger binds one decision to the active run, project, program, working directory and exact arguments.

## Reference inspection

Reuse the M01 process supervisor and M31 SQLite migrations. The M16 implementation uses app-owned Git state because repository configuration can have side effects. Claudexor and Happier inform later provider-protocol decisions. This slice copies no reference code.
