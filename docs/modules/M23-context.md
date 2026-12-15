# M23 Context engineering

MVP 1 uses fixed Rust code to build the context. It projects the approved project instructions, the objective, and a bounded set of conversation evidence and execution evidence. A completed native run gives a synchronization position for that provider, account, environment and permission mode. A provider that returns gets the evidence from between its turns. It does not get the full transcript. Unknown evidence stays unknown.

The projection includes these items, each with a limit.
- Questions, replies and steps.
- The file receipts of real Keep and Undo actions.
- The completion status and exit code of Codex commands.

A separate evidence cursor makes the receipts that were recorded after an earlier turn available when work returns to that provider. The current project record goes with each turn. In Project Instructions, a line that starts with `Decision: ` or `Open requirement: ` is an explicit note from the operator. The app shows these notes in their own sections.

A file receipt records the operation and the path. It does not claim that the working copy still matches the result. A command receipt records what the provider reported. It does not replay the raw arguments. It does not claim that an exit code proves a test passed. Structured test results need the project test runs that M14 approves. Two items stay open: capture of file revisions, and a check of them against the M16 checkpoints.

Keep credentials, tool internals and hidden reasoning out of handoffs. These items are MVP 2: more selective retrieval of files and symbols, context inspection and overhead benchmarks. Test direct retrieval before you add a vector database or a compression model.
