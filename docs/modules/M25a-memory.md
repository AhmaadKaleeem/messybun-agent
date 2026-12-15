# M25a Basic project memory

Release: MVP 1. [IMPLEMENTATION_STATUS.md](../IMPLEMENTATION_STATUS.md) gives the status.

The Instructions box of a project (M03) holds the notes and decisions that the person wrote. The person can read, edit and clear it. It is stored in `messy-bun.db` with a limit of 16 KiB. The app puts it in front of every question in that project. There is no second store. The app never writes to it by itself.

MVP 1 also records confirmed project decisions, with the source and the revision where they are known. Notes, suggestions, observed facts and outdated entries each have their own status. On a handoff, send the current project instructions and the confirmed decisions that apply. Structured decision history and verification dates are not built yet.

## Remaining
- Live check that a stated project rule applies in a new session. This needs a sign-in.
- Retrieval is MVP 2.
