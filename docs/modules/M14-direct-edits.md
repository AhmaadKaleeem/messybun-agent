# Direct edits by Claude Code, built 2026-12-15

[M14 Permissions and approvals](M14-permissions.md)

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
