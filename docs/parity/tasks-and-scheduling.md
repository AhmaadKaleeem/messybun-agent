# Tasks and parallel agents

[Feature parity](../FEATURE_PARITY.md) holds the key to the cells and the short source paths.

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Several tasks running at once | Yes | Yes | Yes | have | S |
| Board showing what is working, done or saved | Yes (Activity) | Yes | Yes | have | S |
| Separate copy of the project per task (Git worktree) | Yes | Yes | Yes | `cz:cezar/src/git-worktree.ts`, `ork:workspace/worktrees.py`, `ad:internal/git/worktreeinclude.go` | M |
| Helper agents inside a task, visible to you | Yes | Yes | Yes | `cz:web/src/routes/task-thread/subagent-dock.ts`, `hp:cli/src/backends/claude/remote/sidechains` | M |
| Large scripted multi-agent runs | ? | Yes (workflows) | Yes (Dynamic Workflows) | `ork:kernel/scheduler.py` (ideas) | L |
| Agent suggests follow-up work | Yes | Yes | ? | new | S |
| One session can read or message another | ? | Yes | Partial (conversation API) | `ad:cmd/agent-deck/session_handoff.go` | M |
| Recover safely after a crash without sending twice | ? | ? | Yes (auto-resume) | have | S |

Sources: [Codex worktrees](https://learn.chatgpt.com/docs/environments/git-worktrees), [Codex subagents](https://learn.chatgpt.com/docs/agent-configuration/subagents.md), [Claude desktop](https://code.claude.com/docs/en/desktop), [Antigravity features](https://antigravity.google/docs/features.md), [Antigravity changelog](https://antigravity.google/docs/changelog).

## Scheduling

| Feature | Codex | Claude Code | Antigravity | Reuse source | Size |
|---|---|---|---|---|---|
| Run a task on a timetable | Yes | Yes | Yes (Automations) | `cz:cezar/src/automations/schedule-runner.ts`, `em:features/automations` | M |
| Repeat inside the same conversation | Yes | ? in desktop | Yes | `cz:cezar/src/automations/deferred-start.ts` | S |
| Run history and "needs attention" list | Yes | Yes | ? | `em:features/automations/api/automation-run.ts` | S |
| Catch up missed runs, keep computer awake | Partial (sleep setting, not Windows) | Yes | ? | new | S |
| Start from an event (email, Slack, GitHub) | Partial (web and mobile) | Yes (cloud) | ? | `cz:cezar/src/automations/github-poller.ts` | L |

Sources: [Codex scheduled tasks](https://learn.chatgpt.com/docs/automations?surface=app), [Claude scheduled tasks](https://code.claude.com/docs/en/desktop-scheduled-tasks), [Antigravity changelog](https://antigravity.google/docs/changelog).
