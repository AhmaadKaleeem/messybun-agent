# Group 4. Orchestration and parallel execution

[Module register](../MODULES.md). How to read an entry: **Now** is current status. **Reuse** names candidate files, their main dependencies and the method. **Accept** is the test that closes the module. Methods are Dependency, Copy, Extract, Bridge, Port and New.

### M19 Adaptive provider and model routing
- **Account and effort choice (MVP 2).** Apply M07 policies and M09 usage, then recommend account, model and effort with reasons. Automatic switching stays off until provider terms allow it.
- **Policies.** Combine eligible accounts, user priorities and reserves, project and model restrictions, reported quota, and native session affinity. Recommend provider, model, account and reasoning based on task evidence. Keep automatic account switching disabled pending policy verification.
- **Depends on.** M07, M08, M09, M14.
- **Reuse.** Own prototype `routeTask.ts` (124 lines, Port first). `agent-router` `router-policy` and `router-decision` crates (Dependency only if they build on Windows).
- **Security.** Never routes past a permission or to a signed-out account; explains each choice.
- **Accept.** Deterministic tests for every rejection reason.
- **Accounts.** Recommends an account; the person confirms. No automatic switching (see M07).

### M20 Workflow planning and delegation
- **Queued tasks (MVP 2).** Tasks can wait in a visible queue that the person can reorder and cancel.
- **Recovery acceptance.** After the app is killed mid-workflow, finished steps are not repeated and the plan continues only when the person says so.
- **Execution graph.** Persist an editable plan with dependencies and admit each step once. Start with the smallest eligible execution and escalate with authorization when evidence, risk or uncertainty warrants it.
- **Depends on.** M19, M14, M26, M31.
- **Reuse.** Prototype `workflowPlan.ts`, `workflowGraph.ts`, `coordinateStep.ts`, `runAgentWorkflow.ts` (Port). `orkestra/src/orkestra/kernel/scheduler.py` (ideas).
- **Security.** Model plans are proposals. The person authorizes a scope (folder, permissions, providers, limits) once, and is asked again only when a step goes outside it.
- **Accept.** A two-step live task with a visible plan.

### M21 Parallel execution and worktrees
- **Isolation.** Link worktrees and their evidence to the conversation and task. Reconcile the environment before transferring context or integrating changes.
- **Depends on.** M17, M20.
- **Reuse.** `cezar/packages/cezar/src/git-worktree.ts` (1,059 lines, Port). `agent-deck/internal/git/worktreeinclude.go` (581 lines, Port).
- **Security.** A worktree is not a sandbox; permissions still apply.
- **Accept.** Two agents change the same file in separate copies and the merge is reviewed.

### M22 Independent verification
- **Provenance.** Verification results are stored against the task and commit they judged.
- **Evidence.** Require checks appropriate to risk, including observable changes, real build and test results, boundary enforcement and independent review where useful.
- **Depends on.** M20.
- **Reuse.** `orkestra/src/orkestra/verify/runner.py` (246 lines, Port). Prototype `independentOf` rule.
- **Security.** The reviewer cannot edit what it judges.
- **Accept.** A second provider rejects a planted defect.

### M27 Performance-based routing feedback
- **Observations.** Record task category, execution settings, retries, duration, context overhead and verified outcomes when available. Performance-based selection waits until after MVP 2.
- **Depends on.** M19, M22, M31. Deterministic routing comes first (D-015).
- **Reuse.** `agent-router` `router-feedback` ideas; `RouteLLM` for later study.
- **Security.** No prompts or code leave the computer.
- **Accept.** Outcomes are recorded and shown before they influence anything.
- **Release.** After MVP 2.
