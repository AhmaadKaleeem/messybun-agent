# Module dependencies and development order

Scope is in [PRD.md](PRD.md). Arrows point from a module to the modules that need it. M02 (desktop shell) is left out because every screen module adds to it. The suffixes `a` and `b` identify the MVP 1 and MVP 2 portions of existing modules.

```mermaid
graph TD
  subgraph MVP1[MVP 1]
    subgraph S1[1 Foundation]
      M01[M01 Core]; M31[M31 Storage]; M32[M32 Discovery]; M03[M03 Projects]; M26a[M26a Crash recovery]
    end
    subgraph S2[2 Native coding, read only]
      M04[M04 Codex]; M05[M05 Claude]; M07[M07 Accounts]; M08[M08 Models]; M10[M10 Conversations]; M11[M11 Resume]; M23a[M23a Incremental context]; M24a[M24a Manual handoffs]; M25a[M25a Basic memory]
    end
    subgraph S3[3 Safe development]
      M16[M16 Checkpoints]; M14[M14 Permissions and commands]; NW[Native writes in M04 and M05]; M15[M15 Review]; M17[M17 Git]; M18[M18 Terminal]; M12[M12 Attachments]
    end
  end
  subgraph MVP2[MVP 2]
    subgraph S4[4 Provider completeness]
      M06[M06 Antigravity]; M09[M09 Quota]; M13[M13 Skills and MCP]
    end
    subgraph S5[5 Intelligent execution]
      M19[M19 Routing]; M20[M20 Planning]; M21[M21 Parallel]; M22[M22 Verification]; M23b[M23b Advanced context]; M24b[M24b Automated handoffs]; M25b[M25b Retrieval]
    end
    subgraph S6[6 Complete internal alpha]
      M26b[M26b Workflow recovery]; M28[M28 Remote]; M29[M29 Notifications]; M30[M30 Installer]
    end
  end
  M01 --> M32 & M26a & M04 & M05 & M14 & M16 & M18 & M06
  M31 --> M03 & M26a & M07 & M10 & M14 & M16 & M25a
  M32 --> M04 & M05 & M06 & M16 & M17 & M30
  M03 --> M17 & M18 & M25a
  M04 --> M08 & M10 & M11 & M13 & NW
  M05 --> M08 & M10 & M11 & M13 & NW
  M06 --> M08
  M10 --> M11 & M12 & M23a
  M11 --> M24a
  M07 --> M24a
  M16 --> M14 & M15 & M17 & NW
  M14 --> NW & M17 & M06 & M13 & M19 & M20 & M28
  NW --> M15
  M07 --> M09 & M19
  M08 --> M19
  M09 --> M19
  M17 --> M21
  M19 --> M20
  M26a --> M20 & M26b & M28 & M29
  M20 --> M21 & M22 & M26b
  M23a --> M24a & M23b
  M24a --> M24b
  M23b --> M24b & M25b
  M25a --> M23a & M25b
```

M27 (routing feedback) comes after MVP 2 and needs M19 and M22.

## Milestones

| Milestone | Order inside | Can run in parallel | Done when |
|---|---|---|---|
| 1 Foundation | M01 and M31, then M32, M03, M26a | M01 with M31, then the other three | A supervised process runs, its record survives a restart, a crash never resends |
| 2 Native coding | M04, M05, M07, then M08, M10, M11, M25a, M23a, M24a | M04 with M05 | Live question, answer, cancel and resume. Manually switch Claude → Codex → Claude within one conversation and carry forward intervening work |
| 3 Safe development | M16, then M14, then native writes, then M15; M17 after M16 and M14 | M18 and M12 with the others | **MVP 1.** Open a project, develop, run tests, review, commit locally, restore, resume later |
| 4 Provider completeness | M06, M09, M13 | All three | Antigravity reads, quota is real or "unknown", skills and MCP are managed |
| 5 Intelligent execution | M23b, M19, M20, then M21, M22, M24b, M25b | M23b with M19 | A task is planned, run in parallel, checked and handed over |
| 6 Complete internal alpha | M26b, M28, M29, M30 | M29 with M30 | **MVP 2.** A phone approves a change and a clean computer installs the app |

M02 starts in milestone 1 with the layout and shared components.

## File modification gate

| Step | Where | Opens when |
|---|---|---|
| 1 Read only | M04, M05 | Exists, not yet live |
| 2 Proposed changes, manual Keep | M15 (current code) | Exists, not yet live |
| 3 Checkpoints and restore | M16 | M31 and M32 done |
| 4 Permissions and approvals | M14 | Step 3 passes |
| 5 Native writes | M04, M05 | Steps 3 and 4 pass and workspace enforcement is verified on Windows, per provider |
| 6 Review and recovery of native writes | M15, M26a | Step 5 |

A provider that cannot pass step 5 stays on step 2 and does not block MVP 1.

## Contracts to agree before parallel work

| Between | Contract |
|---|---|
| M01 and every caller | Start a process, read both outputs, write input, cancel, final state, whether it ever started |
| M31 and M26 | Run record and its states |
| M14 and providers | What is asked, what is answered, default is no |
| M16 and everything that writes | Checkpoint before the change |
