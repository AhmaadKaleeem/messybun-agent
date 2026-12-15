# Typed commands, built 2026-12-15

[M14 Permissions and approvals](M14-permissions.md)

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
