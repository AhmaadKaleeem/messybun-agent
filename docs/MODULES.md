# Module register and architecture

Status: **approved in principle by the owner, 2026-12-14, with the corrections applied below.** No module is implemented until the owner approves its specification. This replaces the nine-module map and the R0 to R9 order in `FEATURE_PARITY.md`. Order and dependencies are in [MODULE_DEPENDENCIES.md](MODULE_DEPENDENCIES.md). Specifications are in `modules/` and are written only when a module starts.

## Method (permanent)

Each module goes through specification, reference inspection, technical design, interface design, implementation, verification and acceptance by the owner. A module is a complete vertical slice from storage to screen. Independent modules run in parallel once their contracts are agreed, and nothing is built against a guessed interface. **A test assertion or acceptance criterion is never weakened to make it pass.** A change to one needs the owner's approval.

Reuse is evaluated in this order: dependency, copy, extract, bridge, port, new. Every "Port" below is provisional until the module specification records why extraction and bridging were rejected.

## Releases

Scope is defined in [PRD.md](PRD.md). The register holds 32 IDs: the 30 named by the owner, M31 storage and M32 runtime discovery (split from M30 at the owner's request).

| Release | Modules |
|---|---|
| MVP 1 | M01, M02, M03, M04, M05, M07, M08, M10, M11, M12, M14, M15, M16, M17, M18, M23 (incremental context), M24 (manual handoffs), M25 (basic), M26 (foundation), M31, M32 |
| MVP 2 | M06, M09, M13, M19, M20, M21, M22, M23 (advanced context), M24 (automated handoffs), M25 (retrieval), M26 (workflows), M28, M29 (notifications), M30 |
| After MVP 2 | M27, M29 (scheduled workflows) |

## Status

This register says what each module owns and how it is accepted. It holds no status. [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md) is the only record of what is built and verified.

## Facts that shape the reuse plan

- **The core engine is Rust by the owner's decision (D-003).** Process control, permissions, routing, session identity, recovery and storage are core, so they use Rust crates, copied Rust or a port. Everything else may keep its language: screens copy React and TypeScript, and helpers may run through a bridge when the specification shows it is safe.
- **Most large implementations are tied to their own app.** Happier and Claudexor files import their internal packages, so extracting them costs more than the file size suggests.
- **Agent Router runs on macOS and Linux only** by its own README, and its runtime, coordinator and feedback crates use `nix`. Its policy and decision crates have no platform dependency but have not been built on Windows.
- **Neither snapshot candidate covers a folder without Git as written.** OpenCode enables snapshots only for Git projects. Agent Deck stores a patch against an existing commit.
- **The earlier prototype holds routing, workflow and handoff code** in `app/apps/cli/src/session/workflows` (about 1,600 lines of TypeScript, tests beside it). It is our own starting point for M19, M20, M22, M24 and M26, ported to Rust.

## Reference revisions and licences

The [reference revisions and licences](register/reference-revisions.md) table lists the revision and licence of each reference repository. Before any file is copied, check the headers of that file and record it in `THIRD_PARTY.md`.

## How to read a module

**Now** is current status. **Reuse** names candidate files, their main dependencies and the method. Methods are Dependency, Copy, Extract, Bridge, Port and New. Files were located and their imports listed; unless stated, their behaviour was not read or run. **Accept** is the test that closes the module.

## Module groups

Each group file holds the register entries of its modules.

- [Group 1. Application foundation](register/group-1-foundation.md): M01, M31, M02, M03, M26, M32
- [Group 2. Native providers and accounts](register/group-2-providers.md): M04, M05, M06, M07, M08, M09, M13, M14
- [Group 3. Development workspace](register/group-3-workspace.md): M10, M12, M15, M16, M17, M18
- [Group 4. Orchestration and parallel execution](register/group-4-orchestration.md): M19, M20, M21, M22, M27
- [Group 5. Context and continuity](register/group-5-context.md): M11, M23, M24, M25
- [Group 6. Access and operations](register/group-6-operations.md): M28, M29, M30

## Requirement ownership

[Requirement ownership](register/requirement-ownership.md) maps each requirement in [PRD.md](PRD.md) (FR-01 to FR-21) to its owner module, its supporting modules and its acceptance gaps. It also holds the acceptance for FR-16.

## Order

Six milestones, in [MODULE_DEPENDENCIES.md](MODULE_DEPENDENCIES.md). Milestones 1 to 3 are MVP 1. M02 runs through all of them.

## Open decisions

1. A licence for Messy Bun itself has not been chosen.
2. Provider terms for using several accounts have not been checked. Anthropic's terms for running Claude Code were checked on 2026-12-15 ([M07](modules/M07-accounts.md)); the owner has not yet agreed to the Commercial Terms.
