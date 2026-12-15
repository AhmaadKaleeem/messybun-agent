# Development lifecycle

The [MVP execution guide](MVP-EXECUTION.md) records what comes next. This document records how work qualifies. It follows the owner's discussion of the development lifecycle.

1. Audit the current code, the acceptance criteria of the module, its dependencies and the prototype.
2. Inspect real implementations in the reference repositories. Record each reuse and license decision.
3. Define a narrow module contract. Test its behavior, its permissions, its failures and its recovery.
4. Build a working slice. Run the Rust, build, fixture and integration checks. Where possible, ask an independent reviewer to inspect the paths that affect safety.
5. Qualify the real desktop behavior and the real provider behavior where they apply. Record the level: implemented, fixture-tested, integration-tested, live-qualified or accepted.
6. Update the module doc, the implementation status and the reuse record. Then go to the next eligible work.

Send these to the owner: authentication, interactive acceptance, license conflicts, irreversible operations and open safety decisions.

Orchestration inside the app is a separate product capability.
