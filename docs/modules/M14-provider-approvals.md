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

## Loaded in this folder
Setup lists what each provider loads. No model turn runs.

| Provider | Source | Lists |
|---|---|---|
| Claude Code | `initialize` control request, `claude plugin list --json`, settings files | skills and commands, agents, plugins, hooks |
| Codex | `skills/list`, `plugin/list` (local), `hooks/list`, `mcpServerStatus/list`, `agents` folders | skills, plugins, hooks, servers, agents |

- Claude Code hooks from plugins are not listed one by one.
- Codex App Server has no request for custom prompts. Use a skill.

## Folder hooks and agents in Codex
Codex skips a folder's `.codex` until it trusts the folder and each hook. A trusted turn passes both as `-c` overrides for that run. The person's `config.toml` does not change. Changed hooks run without a new review.

## Plugin catalog
The Plugins button (`plugins.tsx`) lists each provider's own catalog, per account. Plugins have their own screen because they install per folder and cost context in every chat. Descriptions are one short line.

| Provider | List | Install | Remove |
|---|---|---|---|
| Claude Code | `claude plugin list --available --json` | `claude plugin install --scope user` (All folders) or `--scope local` (This folder) | `claude plugin uninstall`, or `disable` and `enable` |
| Codex | `plugin/list`, local marketplaces | `plugin/install`, for every folder | `plugin/uninstall` |

- Install asks first. Claude Code asks All folders or This folder. The folder choice needs a trusted folder. Codex plugins are global, so Codex asks nothing more.
- Turn off keeps a plugin installed and removes what it adds to the context. Codex has no turn off.
- An installed Claude Code plugin shows what it adds to every chat. The number is the "Always-on" line of `claude plugin details`.
- The remote Codex catalog is over 100 MB, so the app does not list it.

## Connectors and servers
The Connectors button (`connectors.tsx`) opens a list of accounts. Pick one to see its connectors and servers with their state. Each account has its own.

- The app loads every account's list at start (`connector-store.ts`). Claude Code and Codex load side by side. Within one provider the accounts load one after another.
- A connector that another account of the same provider has connected shows "Also in <account>". If this account lacks it, the row shows "Connected in <account>".

- Claude Code: the `claude.ai` entries of `claude mcp list` are connectors. Other entries are servers. Sign in runs `claude mcp login` in its own window. Unlink opens claude.ai/customize/connectors, because Claude Code keeps no connector credentials here and has no unlink command.
- Codex: `app/list` lists the connected apps first and at most 30 others. Turn off and Turn on write `apps.<id>.enabled` in `config.toml` with `config/value/write`. This takes about 30 seconds. Connect opens the app's install page. `mcpServerStatus/list` gives the servers.
- Add a server searches the public MCP registry (registry.modelcontextprotocol.io) with `curl.exe`. It lists servers that run on the web, with no placeholder in the address. Anyone can publish there, so Add asks first. Add runs `claude mcp add --scope user --transport http` or `codex mcp add --url`. Remove runs the matching `mcp remove`.
- Antigravity has no agent command line to run, so it has no list yet.

## Context meter
The Context button of a chat shows two counts, each with its own compact.

- **Provider row.** Claude Code gives a count by part (system prompt, tools, skills, messages) from its `get_context_usage` request, for a trusted folder. Codex gives the count of its last turn (`thread/tokenUsage/updated`), kept per chat, so it shows after the next reply. Compact runs `claude -p --resume <session> /compact` or Codex `thread/compact/start`. Both use the account once. Claude Code also has an Auto-compact size, passed as `--autocompact`.
- **Messy Bun row.** Messy Bun counts its own record of the chat (4 characters per token, an estimate) and what it would send to a provider that cannot resume. Summarize chat asks the open provider, read-only, for a short summary under fixed headings. Messy Bun keeps it per chat. A handoff without a native session then sends the summary and the turns after it. The recorded turns stay whole.

## Node.js
The installer ships Node.js (with npm and npx) in the `node` folder next to the app, and shows a notice. It does not change the Node.js on the computer. A provider process finds this copy only after the person's own PATH, so the person's Node comes first.

- `desktop/scripts/fetch-node.ps1` downloads the pinned official zip and checks its SHA-256 against `SHASUMS256.txt`. Run it before a build. The folder `desktop/src-tauri/resources` is not committed.
- Build the installer with `cargo install tauri-cli --version "^2"` once, then `cargo tauri build` in `desktop`. It makes an NSIS installer. `installer-hooks.nsh` shows the notice.
- A plain `cargo build` has no installer. Copy `resources/node` next to the program to test it.

## Live progress
A run shows its steps as they happen, with the elapsed time and the provider's task list.

- Claude Code: the task list needs `--allowedTools TaskCreate,TaskUpdate` in this mode.
- Codex: `turn/plan/updated`.
- A step names the command that runs. Secrets are redacted first.
- The task list is not saved. Steps are saved.

## Codex's own text
The app shows what Codex writes, as written. Lines that hold a secret are removed first.

- Progress notes and reasoning summaries appear between the steps. Claude Code: its `thinking` blocks.
- The approval card shows the reason that the provider gives. Claude Code: `description`, `decision_reason` or `title` of the request.
- Not yet run with a real account in the built app.

## Limits
- Hooks and the allow rules in the person's own settings run without a prompt in Messy Bun. The trust dialog says this.
- A command that the person allows can change anything that the person can change. It is not limited to the folder.
- A read-only folder keeps the earlier restrictions unchanged. For Codex, a read-only turn already reads the person's own Codex configuration.
- Removing trust removes all rules of the folder.
- A server state is a connection check. It is not a safety review.
- A project `.mcp.json` server loads in a trusted folder, although `claude mcp list` shows it as waiting for approval.
- A Codex file change is never saved as a rule, because the same file name can carry new content.

## Checks
- `cargo test --locked --test approvals`: no yes means deny, and a rule matches one folder, one provider and one exact action.
- `cargo test --locked --test live_approvals -- --ignored`: with real accounts, a denied command writes nothing and an allowed command runs.

## Live results, 2026-12-17
| Item | Claude Code | Codex |
|---|---|---|
| Skills | Loaded from the folder | Loaded from `.agents/skills` |
| Project instructions | `CLAUDE.md` read | `AGENTS.md` read |
| Hooks in the folder | Ran | Ran, with the session override |
| Custom agents and commands | Listed at start | Folder agent seen. No custom prompts request |
| MCP tool call | Asks, deny holds | Asks. Probed with a server passed on the command line |
| File change | Asks as a tool call | Asks with the diff, deny holds |

The built app was driven on Windows with Claude Code: trust, server list, Allow, Always allow, saved rule, Remove and Deny. With Codex: Setup lists, folder hook, approval card and Allow once.

## Codex direct edits in an untrusted folder (decided 2026-12-17)
Not built, by the owner's decision. Only a trusted folder lets a provider change files. The app asks "Do you trust this folder?" when the person adds it. Cancel keeps the folder read only.

A live test the same day showed why. Codex's `workspace-write` sandbox refused the outside folder, a junction, `.git` and `.codex`. It allowed writes to `.vscode`, `.husky`, `.env` and `.pem` files. A trusted folder accepts this, because the person chose to trust it, and Codex behaves the same in its own app.
