# Requirement ownership

Requirements are in [PRD.md](../PRD.md). The owner module holds the acceptance criteria.

| FR | Subject | Owner | Supporting | Acceptance gap |
|---|---|---|---|---|
| 01 | Projects and instructions | M03 | M17, M21 | |
| 02 | Native Codex and Claude Code | M04, M05 | M01, M08, M10, M13, M14, M32 | |
| 03 | Several accounts | M07 | M11, M31, M32 | |
| 04 | Manual mode | M08 | M02, M07, M10 | |
| 04b | Auto and Orchestrated | M19 | M20 | |
| 05 | Routing and account policy | M19 | M07, M08, M09 | |
| 06 | One conversation, structured context | M24 | M10, M11, M23 | |
| 07 | Parallel tasks and verification | M21 | M20, M22 | |
| 08 | Persistent conversations and sessions | M11 | M10, M31 | |
| 09 | Local Git and optional publishing | M17 | M16 | |
| 10 | Remote control | M28 | M14, M29 | Criterion covers approval and revocation only |
| 11 | Interrupted runs | M26 | M01, M31 | |
| 11b | Workflow recovery | M20 | M26 | |
| 12 | Learning from outcomes | M27 | M19, M22 | |
| 13 | Antigravity, usage, skills and MCP management | M06, M09, M13 | M32 | |
| 14 | Approved commands | M14 | M01 | |
| 15 | Checkpoints | M16 | M31, M32 | |
| 16 | Native modifications | M04, M05 | M14, M15, M16 | Added below |
| 17 | Attachments, terminal, explorer, Settings | M12, M18, M02 | M10 | |
| 18 | Project memory | M25 | M23 | |
| 19 | Windows installer | M30 | M32 | |
| 20 | Background, queued and scheduled work | M29 | M01, M20, M28 | |
| 21 | Development provenance | M17 | M22, M25 | No criterion yet |

**Acceptance for FR-16.** With writes enabled, a write outside the project is refused by an operating system boundary, a checkpoint exists before every write, and a live change is reviewed and reverted.

**Not tied to an FR.** The performance and accessibility targets (M02) and the account capacity target (M07). Startup and memory have never been measured.

[Module register](../MODULES.md)
