# M14 native setup and provider approvals

[M14 Permissions and approvals](M14-permissions.md). Covers the native capability part of [M04](M04-codex.md) and [M05](M05-claude.md). Decided by the owner on 2026-12-17.

## Behavior
- A folder is read-only until the person trusts it. The app asks once for each folder. The person can remove the trust.
- A trusted folder loads the person's own Claude Code and Codex setup: skills, plugins, MCP servers, hooks and project files.
- In a trusted folder the provider asks before an action that its own rules do not allow. The app shows the exact action.
- The person chooses Allow once, Always allow or Deny. Stop, close and error deny.
- Always allow saves a rule for one folder, one provider and the exact action text. Any change asks again.
- Setup, in a trusted folder, lists the saved rules with Remove. It lists the MCP servers that `claude mcp list` reports, with their state. It shows no server targets, because they can hold keys.
- The app saves a checkpoint before a trusted turn. If it cannot, the turn does not start.

## Permission levels
The person chooses one level for each trusted folder. A checkpoint is saved first at every level.

| Level | Claude Code | Codex |
|---|---|---|
| Asks for approval | `--permission-mode manual` | read-only sandbox, `on-request` |
| Asks when needed | `--permission-mode acceptEdits` | workspace-write sandbox without temporary folders, `on-request` |
| Never asks | `--permission-mode bypassPermissions` | `danger-full-access`, `never` |

- Never asks has its own confirmation each time the person selects it. At this level a hostile prompt can act without an approval.
- Asks when needed: Claude Code also deletes and moves files in the folder without asking.

## MCP servers
Setup can add an https server for the folder with `claude mcp add`. Sign in opens `claude mcp login` in its own terminal. The app does not remove servers.

## Limits
- Hooks and the allow rules in the person's own settings run without a prompt in Messy Bun. The trust dialog says this.
- A command that the person allows can change anything that the person can change. It is not limited to the folder.
- A read-only folder keeps the earlier restrictions unchanged. For Codex, a read-only turn already reads the person's own Codex configuration.
- The app lists Claude Code MCP servers only. It does not list skills, plugins, hooks, agents or commands. Removing trust removes all rules of the folder.
- A server state is a connection check. It is not a safety review.
- A project `.mcp.json` server loads in a trusted folder, although `claude mcp list` shows it as waiting for approval.
- Codex hooks in the folder's own `.codex` directory did not load in a live probe on 2026-12-17. Codex hooks in the person's Codex home load.
- A Codex file change is never saved as a rule, because the same file name can carry new content.

## Checks
- `cargo test --locked --test approvals`: no yes means deny, and a rule matches one folder, one provider and one exact action.
- `cargo test --locked --test live_approvals -- --ignored`: with real accounts, a denied command writes nothing and an allowed command runs.

## Live results, 2026-12-17
| Item | Claude Code | Codex |
|---|---|---|
| Skills | Loaded from the folder | Loaded from `.agents/skills` |
| Project instructions | `CLAUDE.md` read | `AGENTS.md` read |
| Hooks in the folder | Ran | Did not load |
| Custom agents and commands | Listed at start | Not checked |
| MCP tool call | Asks, deny holds | Asks. Probed with a server passed on the command line |
| File change | Asks as a tool call | Asks with the diff, deny holds |

The built app was driven on Windows with Claude Code: trust, server list, Allow, Always allow, saved rule, Remove and Deny. Codex was not driven in the built app.
