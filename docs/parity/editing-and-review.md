# Editing and diff review

[Feature parity](../FEATURE_PARITY.md) holds the key to the cells and the short source paths.

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Agent creates and changes files | Yes | Yes | Yes | `cx:harness-codex/src/sandbox.ts`, `cx:harness-claude/src/access-args.ts` | M |
| See what changed, line by line | Yes | Yes | Yes | `em:features/source-control/browser/diff-view`, `cx:core/src/diff.ts` | M |
| Comment on a changed line and send it back | Yes | Yes | Yes | `em:features/source-control/api/browser/diff-view/stores/draft-comments-store.ts` | M |
| Accept or reject each change | Partial (revert) | Yes (Manual mode) | Yes (IDE) | `cx:workspace/src/revert.ts` | M |
| Undo: go back to an earlier point | Partial (revert) | ? in desktop (CLI has rewind) | Partial (conversation undo) | `cx:workspace/src/object-revert.ts`, `ad:internal/git/task_checkpoint.go` | M |
| Ask another agent to review the changes | Yes | Yes | ? | `cx:orchestrator/src/diffReview.ts` | M |
| Commit and push | ? | ? | Yes | `hp:cli/src/scm/backends/git` | M |
| Create and follow a pull request | Yes | Yes | Yes | `em:features/github` | L |
| Open and preview files (documents, images, PDF, notebooks) | Yes | Yes (can edit) | Yes | `em:features/editor` | M |
| Open in another editor or in the file manager | ? | Yes | ? | new (Tauri opener) | S |

Sources: [Codex code review](https://learn.chatgpt.com/docs/code-review.md), [Codex changelog](https://learn.chatgpt.com/docs/changelog), [Claude desktop](https://code.claude.com/docs/en/desktop), [Claude checkpointing](https://code.claude.com/docs/en/checkpointing), [Antigravity editor review](https://antigravity.google/docs/ide/review-changes-editor/), [Antigravity changelog](https://antigravity.google/docs/changelog).
