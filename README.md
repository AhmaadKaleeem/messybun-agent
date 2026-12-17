<p align="center"><img src="desktop/public/mark.png" alt="Messy Bun logo" width="128" height="128"></p>

<h1 align="center">Messy Bun Agent</h1>

<p align="center"><b>Your agents. One workspace.</b></p>

Messy Bun Agent is a Windows desktop app that runs several Claude Code accounts and several Codex accounts side by side in one window. Each account keeps its own sign-in, limits, plugins and connectors. You can switch account or provider in the middle of a chat and carry on.

> Early work. There is no installer and no release yet. You run it from source.

## Why use more than one account?

Plans have limits. People also keep work and personal accounts, or share a team seat. Today each Claude Code or Codex account lives in its own terminal profile, with its own history. Switching means signing out, signing in and explaining the task again.

Messy Bun keeps all accounts open at once. Pick the account for each chat from a list. When one account runs low, open the same chat with another one.

| | Claude Code and Codex alone | With Messy Bun |
|---|---|---|
| Two Claude Code accounts | Sign out, sign in, start over | Both listed. Pick one per chat |
| Claude Code and Codex on one task | Two tools, two histories | One chat. Switch provider in the middle |
| Usage limits | Check each tool by hand | Plan, models and limit windows for every account |
| Connectors and plugins per account | Open each app to compare | One list per account. A shared connector shows where else it is connected |
| Undo an agent's change | Depends on the tool | A restore point is saved before an agent changes files |

## What is Messy Bun?

Messy Bun is a control layer above the native agents. Codex stays Codex. Claude Code stays Claude Code. They keep their own sign-in, their own sessions and their own tools. Messy Bun adds the parts they lack when you use many accounts. You get one history, one account list and one place to review changes.

## What can I do with it?

- **Run many accounts.** Add several accounts for each provider. Each has its own profile, so they never mix.
- **Switch without losing the thread.** Move a chat to another account or provider. The next agent gets the recent turns, and a short summary for long chats. Claude Code, then Codex, then Claude Code again has worked on real accounts.
- **Keep one environment per folder.** Each folder has its own chats, instructions and history, stored on your computer.
- **Decide what an agent may change.** A new folder is read-only. Trust it, then choose how often the agent asks. The levels are every action, when needed, or never. A restore point comes first.
- **Review and undo.** Keep or reject each suggested change, compare versions line by line and put a file back. Local Git is built in.
- **See the context.** A meter shows what a provider holds, split by part. Compact it from the app.
- **Manage plugins and connectors.** Plugins show what they add to every chat. Connectors are listed per account.

## How do I start?

You need Windows 11, Git, and Codex, Claude Code or both. Messy Bun finds them on your computer.

1. Build and start the app (see below).
2. Open **Accounts**, then add each account you use and sign in on the provider's own page.
3. Choose **Add folder**. Messy Bun asks if you trust it. Cancel keeps it read-only.
4. Pick a provider and account for the chat, then ask your question.

## Is it safe?

- Sign-in stays with Codex and Claude Code. Messy Bun never sees or stores a password.
- Accounts never share a profile, so one account never reads another's sign-in.
- A copied server address never carries a token.
- A folder you have not trusted is read-only for both agents.
- In a trusted folder, an agent asks according to the level you chose.
- A command you type runs only after you approve it, in a protected area with no internet.
- Messy Bun pushes and publishes nothing for you.

Know the limits. Codex's own sandbox allows writes to files such as `.env` and `.vscode` inside a trusted folder, so trust only folders you know. Restore points skip files your Git ignores and files over 10 MB.

## What works today?

| Works with real accounts | Built, tested on samples | Not built yet |
|---|---|---|
| Questions, streaming and stop for both agents. Resume. Switching between Claude Code and Codex. Approvals and trust levels. Usage windows. Plugin and connector lists. | Several accounts per provider, change review, restore points, local Git screens, the Messy Bun summary. | Terminal and file explorer, attachments, Antigravity, several agents on one task, remote access, installer. |

Detail for every module is in [docs/IMPLEMENTATION_STATUS.md](docs/IMPLEMENTATION_STATUS.md).

## How do I build it?

You need Rust, Node.js and Git.

```powershell
cd desktop
npm install
npm run build
cd src-tauri
cargo build --release --features tauri/custom-protocol
```

The program is `desktop/src-tauri/target/release/messy-bun-desktop.exe`. Run the core tests from the repository root.

```powershell
cargo test --locked
```

Tests that use a real account are marked `ignored`. Run them with `-- --ignored` and your own sign-in.

## Frequently asked questions

**Does Messy Bun replace Claude Code or Codex?** No. It runs the real tools. You still need your own accounts.

**Does it store my password or token?** No. Sign-in happens on the provider's page and stays with the provider's tool.

**Can I use two Claude Code accounts at once?** Yes. Add both on the Accounts page and pick one for each chat.

**Does it work on macOS or Linux?** Not yet. It targets Windows 11.

**Which providers are supported?** Claude Code and Codex. Google Antigravity is planned.

## Learn more

- [PRODUCT.md](PRODUCT.md) and [docs/PRD.md](docs/PRD.md) say what Messy Bun is for.
- [docs/MODULES.md](docs/MODULES.md) lists the modules and their order.
- [DESIGN.md](DESIGN.md) is the interface contract.
- [ENGINEERING.md](ENGINEERING.md) has the rules for code and security.
- [THIRD_PARTY.md](THIRD_PARTY.md) lists reused code.

No licence is chosen yet.
