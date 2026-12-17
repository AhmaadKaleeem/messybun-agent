# Messy Bun Agent

**Your agents. One workspace.**

Messy Bun is a Windows desktop app for developers who use Codex and Claude Code. Both agents run in one window, with your own accounts, in the folders you choose. When one account runs out, you carry on in the same chat with another.

> Early work. There is no installer and no release yet. You run it from source.

## Why it exists

You pay for more than one AI coding tool, and often for more than one account. Each tool keeps its own history, its own limits and its own settings. Switching means copying context by hand and losing the thread.

Messy Bun keeps the thread. The agents stay native, so Codex is still Codex and Claude Code is still Claude Code. Messy Bun sits above them and keeps your chats, folders and accounts in order.

## What you can do

- **Ask either agent about a folder.** Watch the answer arrive, see the steps it takes, and stop it at any time.
- **Switch provider or account in the middle of a chat.** Messy Bun sends the next agent the recent turns of the chat, and a short summary for long chats. Claude Code, then Codex, then Claude Code again has worked on real accounts.
- **Use several accounts per provider.** Each keeps its own sign-in, limits and connectors. The Accounts page shows plan, models and usage windows.
- **Keep every folder as its own environment.** Each folder has its own chats, instructions and history, stored on your computer.
- **Decide what an agent may change.** A folder starts read-only, and agents only suggest changes. Trust a folder and pick how often the agent asks: for every action, when needed, or never. Messy Bun saves a restore point before an agent changes files.
- **Review and undo.** Keep or reject each suggested change, compare versions line by line, and put a file back. Local Git is built in for saving work and reading history.
- **See what fills the context.** A meter shows what the provider holds, split by part. Compact it from the app. Messy Bun also keeps its own count and a short summary of long chats.
- **Manage plugins and connectors.** Plugins are listed with what each one adds to every chat, and you can turn off or uninstall them. Connectors are listed per account. If another account of the same provider has a connector, the row says so.

## Get started

You need Windows 11, Git, and Codex, Claude Code or both. Messy Bun finds them on your computer.

1. Build and start the app (see below).
2. Open **Accounts** and sign in. The sign-in happens on the provider's own page.
3. Choose **Add folder**. Messy Bun asks if you trust it. Cancel keeps it read-only.
4. Pick a provider, account, model and effort, then ask your question.

## Safety

- Sign-in stays with Codex and Claude Code. Messy Bun never sees or stores your password.
- A copied server address never carries a token, and connector sign-ins stay with their provider.
- A folder you have not trusted is read-only for both agents.
- In a trusted folder, an agent asks according to the level you chose. A checkpoint comes first.
- A command you type runs only after you approve it, in a protected area with no internet.
- Deleting a folder in the app removes only what the app saved. Your files stay.
- Messy Bun pushes and publishes nothing for you.

Know the limits. Codex's own sandbox allows writes to files such as `.env` and `.vscode` inside a trusted folder, so trust only folders you know. Checkpoints skip files your Git ignores and files over 10 MB. Read-only mode uses each tool's own rules and has not been tested against hostile instructions.

## Where it stands

| Works with real accounts | Built, tested on samples | Not built yet |
|---|---|---|
| Questions, streaming and stop for both agents. Resume. Switching between Claude Code and Codex. Approvals and trust levels. Usage windows. Plugin and connector lists. | Several accounts per provider, change review, checkpoints, local Git screens, the Messy Bun summary. | Terminal and file explorer, attachments, Antigravity, several agents on one task, remote access, installer. |

Detail for every module is in [docs/IMPLEMENTATION_STATUS.md](docs/IMPLEMENTATION_STATUS.md).

## Build from source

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

## Learn more

- [PRODUCT.md](PRODUCT.md) and [docs/PRD.md](docs/PRD.md) say what Messy Bun is for.
- [docs/MODULES.md](docs/MODULES.md) lists the modules and their order.
- [DESIGN.md](DESIGN.md) is the interface contract.
- [ENGINEERING.md](ENGINEERING.md) has the rules for code and security.
- [THIRD_PARTY.md](THIRD_PARTY.md) lists reused code.

No licence is chosen yet.
