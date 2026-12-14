# Messy Bun Agent: product spec

Status: draft, not published to an issue tracker (none is configured). Synthesized 2026-12-14 from PRODUCT.md, docs/PRD.md, docs/DECISION_REGISTER.md, docs/IMPLEMENTATION_STATUS.md and docs/FEATURE_PARITY.md.

**Motto:** Your agents. One workspace.

**Purpose:** One workspace for managing, coordinating and using native AI coding agents without losing what each can do.

## Problem Statement

People who use several AI assistants on a Windows computer juggle separate apps, terminals and accounts. They lose track of which account and project a task belongs to, cannot easily see what an agent wants to change, and many are not comfortable in a terminal.

## Solution

One Windows desktop workspace that runs each agent through its own native runtime, sign-in and session identity. A single Rust control plane keeps tasks separated by account and project. The person sees who is doing what, and keeps or undoes every proposed change.

Principles:

1. Show only what is real. Unknown stays unknown.
2. Provider identity and account are always visible next to their work.
3. Keyboard first.
4. Running work never blocks reading and never dispatches twice.
5. Reuse before writing.

## User Stories

First run and accounts

1. As a non-technical user, I want a first-run guide in plain words, so that I can start without using a terminal.
2. As a user, I want to be told when a provider tool is missing and be helped to install it, so that setup does not stop me.
3. As a subscriber, I want to sign in with my own subscription through the provider's native sign-in, so that I do not need an API key.
4. As a user with several accounts, I want a profile per account with separate sign-in, so that work and personal use never mix.
5. As a user, I want the provider and account shown next to every task, so that I know what I am spending.
6. As a user, I want my credentials to stay with the provider tool or the operating system, so that the app never stores a secret.
7. As a user, I want remaining quota and reset time when the provider reports them, and "unknown" otherwise, so that I can plan without being misled.

Chat and sessions

8. As a user, I want to choose a project folder, so that the agent works on the right files.
9. As a user, I want to switch between saved projects, so that I do not pick folders again.
10. As a user, I want to choose the model and effort level, so that I control quality and cost.
11. As a user, I want the answer to appear as it is written, so that I know it is working.
12. As a user, I want to stop a running answer, so that I can correct course.
13. As a user, I want to ask follow-up questions that resume the provider's native session, so that context is not lost.
14. As a user, I want my history to survive a restart, so that I can return to earlier work.
15. As a user, I want to search past chats, so that I can find an answer again.
16. As a user, I want to see which files were read and which commands ran, so that I can trust the result.
17. As a user, I want a notification when a task finishes or waits for me, so that I can do something else.
18. As a user, I want to attach files and images, so that I can show the agent what I mean.

Safety and changes

19. As a user, I want the agent to be read-only unless I allow more, so that nothing changes by surprise.
20. As a user, I want to review each proposed change line by line, so that I understand it before accepting.
21. As a user, I want to keep a change, so that only approved edits reach my files.
22. As a user, I want to undo a kept change, so that a mistake is not permanent, even without Git.
23. As a user, I want the agent to ask before running a command, so that I stay in control.
24. As a user, I want a task interrupted by a crash marked "Stopped early" and not re-sent, so that nothing runs twice.
25. As a user, I want agent output shown as text and never as executable markup, so that hostile content cannot act on my machine.

Running several agents

26. As a user, I want to run several tasks at once and see each state, so that I can work in parallel.
27. As a developer, I want a separate project copy per task, so that agents do not overwrite each other.
28. As a user, I want Manual, Auto and Orchestrated modes, so that I decide how much the app chooses.
29. As a user, I want routing to explain why it picked an agent or account, so that I can trust or override it.
30. As a user, I want to hand a task from one agent to another without sharing credentials, so that I can use the best one for each step.
31. As a developer, I want Git status, diffs and branches, with destructive actions needing my approval, so that the repository stays safe.

Later

32. As a user, I want to run a task on a schedule with run history, so that routine work happens without me.
33. As a user, I want to watch and approve work from my phone over a secure, revocable connection, so that I am not tied to the desk.
34. As a user, I want Antigravity as a third provider, read-only until its isolation is verified, so that I can use it safely.
35. As a developer, I want a terminal, preview browser, MCP and skills, so that I do not need to leave the workspace.

Accessibility

36. As a keyboard user, I want every action reachable from the keyboard, so that I do not need a mouse.
37. As a user with low vision or motion sensitivity, I want WCAG 2.2 AA contrast, reduced motion and no state shown by color alone, so that I can use the app comfortably.

## Implementation Decisions

- Independent product, not a fork (D-002). The Happier prototype is preserved for reference.
- Rust is compulsory for the core: process lifecycle, routing, permissions, session identity, recovery and persistence. React and TypeScript own presentation, inside Tauri.
- Codex, Claude Code and Antigravity are peers. Runtime, account, model and workflow role are separate concepts.
- Provider protocols are translated at the adapter boundary. An unsupported capability is explicit and never faked.
- Providers stay read-only. The app writes a change only after the person keeps it (D-021, write path still proposed).
- An account profile stores a name and a config directory, never a secret.
- Antigravity workspace-write stays blocked (D-009).
- Persistence is planned as local-first SQLite (proposed). Remote access is planned over Axum (proposed). Routing is deterministic first, learned later.

## Testing Decisions

- A good test checks external behavior through a public boundary, not internal structure.
- Proposed primary seam: the Rust library boundary that the Tauri commands call, driven by recorded or fake provider output. Existing tests for Codex readiness, Claude streaming, accounts and edits already use this level.
- Secondary existing seam: the TypeScript self-checks for task, edit and Markdown logic.
- A fixture test is never reported as a live test. Each provider feature needs one signed-in live run to count as Live-qualified.

## Out of Scope

- API-key billing (refused on purpose today).
- Antigravity write access until isolation is verified.
- Machine-learned routing before deterministic routing works.
- Cloud execution, plugin store and automatic updates in the first releases.
- Invented quota, usage, testimonials or metrics.

## Further Notes

- Nothing has been run against a signed-in provider yet. The next task is a live Codex and Claude run: ask for a small fix, keep it, undo it, record the result.
- Release order is in docs/FEATURE_PARITY.md. Parts of its "Messy Bun today" column are older than docs/IMPLEMENTATION_STATUS.md (follow-ups and reviewed edits now exist).
- The product is meant to become public and open source. No license has been chosen.
