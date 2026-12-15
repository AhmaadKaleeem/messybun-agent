# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users
The first users are developers who have several AI coding subscriptions on Windows (owner, 2026-12-14, see docs/PRD.md). The words and the first run must work for a person who has never used a terminal. The owner uses the app now. It will become a public open-source product.

## Product Purpose
Messy Bun puts native AI coding agents in one workspace. You manage them, coordinate them and use them without losing what each one can do. Tagline: "Your agents. One workspace."

## Positioning
Each agent keeps its native runtime, its native sign-in and its native session identity. One Rust control plane sits above them. Tasks stay separate by account and by project.

## Operating Context
A Tauri desktop window that sits beside an editor and a terminal. It is keyboard first. Remote web and mobile access are planned.

## Capabilities and Constraints
[docs/IMPLEMENTATION_STATUS.md](docs/IMPLEMENTATION_STATUS.md) tracks what works today. The screen shows a capability that is not built only as disabled and labelled. The app shows provider output as text and never as HTML.

## Brand Commitments
Name: "Messy Bun Agent". Short name: Messy Bun. The logo is supplied. You can remove its background (user, 2026-12-14). Brand colors: violet `#8B5CF6` for Messy Bun, jade `#10A37F` for Codex, terracotta `#D97757` for Claude, blue `#4285F4` for Antigravity. Direction: precise, calm, capable.

## Evidence on Hand
There are no users, testimonials or metrics. Do not invent any.

## Product Principles
1. Show only what is real. Unknown stays unknown.
2. Show the provider and the account next to their work at all times.
3. Keyboard first.
4. Running work never blocks reading. Running work never starts twice.
5. Reuse before you write.

## Accessibility & Inclusion
Meet WCAG 2.2 AA. Give full keyboard access. Respect reduced motion. Never show a state by color alone.
