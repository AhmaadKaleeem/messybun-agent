# Product definition and requirements

Status: **scope approved by the owner, 2026-12-14.** Module status is in [MODULES.md](MODULES.md), order in [MODULE_DEPENDENCIES.md](MODULE_DEPENDENCIES.md).

See the [MVP execution guide](MVP-EXECUTION.md) for the release walkthrough and current priorities.

The [development lifecycle](DEVELOPMENT_LIFECYCLE.md) defines qualification and progression. The [native capability requirement](FEATURE_PARITY.md#permanent-native-capability-requirement) applies to every supported runtime.

## Product

Messy Bun Agent is a local-first AI development workspace that brings native coding agents, accounts, project environments and development workflows into one application. Its Intelligence Engine owns provider-independent conversation state, native session relationships, project knowledge and execution evidence. Deterministic Rust manages policy and state. Existing eligible agents supply reasoning when needed, with no separate paid coordinator. It is not a foundation model, a general chatbot or a replacement for a full editor.

**First users.** Developers with several AI coding subscriptions and authorized accounts, several projects, and a wish to control code changes and local history. The owner is the first user; building a real project such as Fixious or Todow through Messy Bun is the main test. Interface wording stays plain enough for someone who does not use a terminal (owner, 2026-12-14).

**Pillars.** Unified native agents. Account and subscription management. Intelligent orchestration. Context and continuity. Safe software development. Development from anywhere.

**Intended differences** (not a claim that no other product has them): several native runtimes and authorized profiles, adaptive provider, model and effort selection, continuity across providers, coordinated agents, checkpoints plus real local Git, persistent project knowledge, parallel worktrees, remote continuation.

## Operating modes

No request is forced through a multi-agent workflow.

| Capability | Manual | Auto | Orchestrated |
|---|---|---|---|
| Provider | Person | Messy Bun | Messy Bun |
| Account | Person | Recommended, person confirms | Recommended, person confirms |
| Model and effort | Person | Adaptive | Per task |
| Task decomposition | No | Optional | Yes |
| Several agents | Not required | When justified | Yes |
| Parallel worktrees | Optional | Optional | Yes |
| Independent review | Optional | Optional | Supported |

MVP 1 has Manual mode. Auto and Orchestrated arrive in MVP 2.

## Releases

[Releases](prd/releases.md) compares MVP 1 and MVP 2 for each capability. MVP 1 makes Messy Bun the daily development environment of the owner. MVP 2 makes it an intelligent multi-agent environment. MVP 1 is usable without any MVP 2 integration. Together they are the internal alpha.

## Requirements

[Requirements](prd/requirements.md) lists FR-01 to FR-21, each with its release. [Requirement ownership](register/requirement-ownership.md) maps each one to its modules.

## File modification order

Each step is finished and verified before the next is enabled.

1. Read-only agent execution.
2. Proposed changes with manual acceptance.
3. Automatic checkpoints and verified restoration.
4. Permission enforcement and approval handling.
5. Native workspace modifications.
6. Change review and recovery.

Checkpoints keep the person's existing changes and never touch the Git staging area. **A checkpoint or a worktree is not a security boundary.** Commands that affect external systems, databases, installed software, network services or files outside the authorized workspace need their own authorization. Interface wording states the active permission mode.

## Account rules

MVP 1 supports multiple authorized profiles per provider (target five Codex and two Claude), manual same-conversation selection, and profile preferences, groups and project/model restrictions. MVP 2 evaluates user policies for priority, supported quota thresholds and resets, reserves, alternatives, eligibility and session affinity. Recommendations require confirmation. Automatic switching stays disabled until each provider's terms and technical restrictions are verified and documented. **Switching accounts is never used to get around a provider restriction.** Anthropic's terms for running Claude Code were checked on 2026-12-15; terms for using several accounts have not been checked.

## Continuity and execution safety

MVP 1 supports manual provider, model, effort, eligible account and permission selection in the same conversation; compatible environment changes require reconciliation before dispatch. A native session can resume only with its own authorized account, compatible environment and supported permission policy. When changing target, send current instructions, objective, decisions, task progress, file and test evidence and unresolved issues as available. Resume an existing session with relevant intervening evidence. No credentials or hidden reasoning in context or provenance.

MVP 2 adds task-aware context retrieval, an editable execution graph, capability-based delegation, adaptive reasoning and progressive escalation, parallel worktrees and risk-based independent verification. Record observable outcomes now so post-MVP learning can use verified evidence.

## Outside the MVP

Cloud execution, custom or ML routing models, graph memory, advanced LLM compression, plugin marketplace, organization management, real-time collaboration, billing, full editor replacement, native phone apps, macOS and Linux packages, complex scheduled workflows, more providers. Antigravity write access waits for verified workspace isolation.

## Engineering rules

- Never weaken an acceptance test to report success.
- Never call a fixture-tested integration live-qualified.
- Never rewrite working reference code only to increase Rust use. Rust is compulsory for the core; supporting parts may keep their stack.
- Never treat Git worktrees or checkpoints as sandboxes.
- Never commit or push Messy Bun's source without the owner's authorization.

## Proposed targets (not measured)

Startup under 5s, idle memory under 300MB excluding providers, 3 concurrent tasks, 8 account profiles, no plaintext credentials, WCAG 2.2 AA, Windows 11 first.
