# M14 Permissions and approvals

Status: In progress. The first slice established a persisted approval ledger using a Git diagnostic. The diagnostic was removed from the Commands UI after owner feedback. History checks Git availability automatically, and approval UI is reserved for commands the user needs to decide about.

## First slice prototype

The Commands control for an opened project requests a Git version check. The decision shows the fixed command, associated project, and actual working folder. Approve runs it once. Deny closes the request. The view streams output, offers Stop, and shows the exit status. The project audit survives restart.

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

## Later slices

Add separately authorized project commands and tests under verified workspace enforcement. An exact project rule must match the canonical folder, absolute executable, and full argument list. Chained commands, redirection and effects outside the workspace require a separate decision. Native provider writes stay gated by M16, M14 and Windows workspace enforcement. The hostile-prompt acceptance criterion stays open until provider requests are covered.

The current Codex read-only transport explicitly declines command and file approval requests after turn admission and stops on unsupported requests. Requests received before a turn is ready stop the exchange. The app sends no native accept response. Claudexor's approval handlers separate read-only refusal from approvals that can bypass the sandbox. Its implementation is reference material, with no source copied.

The project approval ledger now binds one decision to the active run, project, program, working directory and exact argv. Legacy diagnostic approvals cannot authorize scoped project commands. The run ending expires pending requests and marks unresolved running commands interrupted. The ledger match is not an OS sandbox. Wiring an approval to a real project test still requires a qualified execution boundary and a desktop approval flow.

## Open decision
A project command can run any code, so it needs an execution boundary before it is wired up. Proposed on 2026-12-15: try Codex's Windows sandbox first. The other choice is to run with the person's full permissions after each approval. The owner has not chosen. Commands stay unwired until then.

## Reference inspection

Reuse the M01 process supervisor and M31 SQLite migrations. The M16 implementation uses app-owned Git state because repository configuration can have side effects. Claudexor and Happier inform later provider-protocol decisions. This slice copies no reference code.
