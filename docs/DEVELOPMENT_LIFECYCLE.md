# Development lifecycle

The [MVP execution guide](MVP-EXECUTION.md) records what comes next. This document records how work qualifies. It follows the owner's development lifecycle discussion.

1. Audit the current code, module acceptance criteria, dependencies and prototype.
2. Inspect concrete implementations in the reference repositories and record reuse and licensing decisions.
3. Define the narrow module contract and test its behavior, permissions, failure and recovery.
4. Implement a working slice and run Rust, build, fixture and integration checks. Have an independent reviewer inspect safety-sensitive paths where practical.
5. Qualify the real desktop and provider behavior where applicable. Record whether work is implemented, fixture-tested, integration-tested, live-qualified or accepted.
6. Update the module, implementation status and reuse record. Proceed to the next eligible work. Escalate authentication, interactive acceptance, licensing conflicts, irreversible operations and unresolved safety decisions to the owner.

In-app orchestration is a separate product capability.
