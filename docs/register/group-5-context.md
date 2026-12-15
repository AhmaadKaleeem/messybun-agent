# Group 5. Context and continuity

[Module register](../MODULES.md). How to read an entry: **Now** is current status. **Reuse** names candidate files, their main dependencies and the method. **Accept** is the test that closes the module. Methods are Dependency, Copy, Extract, Bridge, Port and New.

### M11 Persistent sessions and resume
- **Depends on.** M31, M04, M05.
- **Reuse.** `claudexor/packages/harness-codex/src/continuity.ts` (118) and `harness-claude/src/continuity.ts` (191), Node only, Port. `happy/packages/happy-cli/src/resume/` (Port).
- **Security.** Session identity stays bound to account, environment, and compatible permissions. An account change cannot bypass usage restrictions.
- **Accept.** A live follow-up after restart uses the native session.
- **Release.** MVP 1.

### M23 Context engineering
- **Structured context.** Built from real project state: actual file changes, command results, test evidence, confirmed decisions and unresolved requirements. Each item keeps its source.
- **Depends on.** M10, M31.
- **MVP 1.** Current project instructions and bounded incremental conversation and execution evidence indexed by the last confirmed native turn.
- **MVP 2.** Task-aware code and knowledge selection, context inspection and overhead benchmarks. See [M23 spec](../modules/M23-context.md).
- **Reuse.** Provider compaction first. `repomix/src/core/packager.ts` (Bridge candidate, decides nothing). `LLMLingua` later.
- **Security.** No credentials or unrelated private files.
- **Accept.** A packed context stays under its budget and lists what it left out.

### M24 Cross-provider handoffs
- **Across accounts.** The same handoff applies when only the account changes.
- **Depends on.** M11, M23.
- **MVP 1.** Manual same-conversation transitions across providers and authorized accounts, including return to the original native session.
- **MVP 2.** Automated handoffs inside authorized workflows.
- **Reuse.** Prototype `contextPacket.ts` (47 lines, Port). `happier/.../claude/handoff/` and `codex/handoff/` (Port).
- **Security.** Handoffs carry no credentials; the person sees the packet.
- **Accept.** Claude investigates, Codex fixes and runs approved tests, Claude resumes its native session and reviews, and the same conversation continues after the app reopens. See [M24 spec](../modules/M24-handoffs.md).

### M25 Persistent project memory
- **Provenance (MVP 2).** A decision can point to the task, commit and evidence behind it.
- **Depends on.** Basic memory: M31, M03. Retrieval: M23.
- **Reuse.** Provider instruction files and native memory first. `mem0` and `graphiti` need Python and more services; decide later.
- **Security.** Memory is visible, editable and deletable.
- **Accept.** A stated project rule is applied in a new session.
- **Release.** MVP 1 covers editable notes and confirmed decisions, with source and revision where available. Distinguish confirmed decisions, suggestions, observed facts and outdated entries. MVP 2 uses task-aware retrieval and verification dates. See [M25a spec](../modules/M25a-memory.md).
