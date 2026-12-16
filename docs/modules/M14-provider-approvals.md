# M14 native setup and provider approvals

[M14 Permissions and approvals](M14-permissions.md). Covers the native capability part of [M04](M04-codex.md) and [M05](M05-claude.md). Decided by the owner on 2026-12-17.

## Behavior
- A folder is read-only until the person trusts it. The app asks once for each folder. The person can remove the trust.
- A trusted folder loads the person's own Claude Code and Codex setup: skills, plugins, MCP servers, hooks and project files.
- In a trusted folder the provider asks before an action that its own rules do not allow. The app shows the exact action.
- The person chooses Allow once, Always allow or Deny. Stop, close and error deny.
- Always allow saves a rule for one folder, one provider and the exact action text. Any change asks again.
- The app saves a checkpoint before a trusted turn. If it cannot, the turn does not start.

## Limits
- Hooks and the allow rules in the person's own settings run without a prompt in Messy Bun. The trust dialog says this.
- A command that the person allows can change anything that the person can change. It is not limited to the folder.
- A read-only folder keeps the earlier restrictions unchanged. For Codex, a read-only turn already reads the person's own Codex configuration.
- The app does not list what a folder loads. It cannot show or remove one saved rule. Removing trust removes all rules of the folder.
- A Codex file change is never saved as a rule, because the request does not carry the new content.

## Checks
- `cargo test --locked --test approvals`: no yes means deny, and a rule matches one folder, one provider and one exact action.
- `cargo test --locked --test live_approvals -- --ignored`: with real accounts, a denied command writes nothing and an allowed command runs.
