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

## User stories

[User stories](spec/user-stories.md) holds 37 stories. They cover first run and accounts, chat and sessions, safety and changes, running several agents, later work and accessibility.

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
