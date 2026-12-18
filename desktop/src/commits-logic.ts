// Pure parts of the Commits view (M17). Self-check: node --experimental-strip-types src/commits.check.ts

export type State = "untracked" | "empty" | "ready" | "detached" | "merging" | "reverting" | "other";
export type Conflict = { path: string; kind: string };
export type Branch = { name: string; commit: string; current: boolean; worktree: string | null; merged: boolean; time: number };
export type Save = { commit: string; index: number; time: number; text: string };
export type Tag = { name: string; commit: string; text: string | null };
export type Worktree = { folder: string; commit: string; branch: string | null; main: boolean };
export type Action = { id: number; time: number; label: string };
/** Every write command gives these, plus its own facts. */
export type Done = { action: number | null; checkpoint: string | null; [fact: string]: unknown };

/** The backend refusal while a run that may write is running. Matches BUSY in ipc/git.rs. */
export const BUSY = "An agent is changing files here. Git actions wait until it finishes.";
export const isBusy = (error: string) => error.includes("An agent is changing files here");

const KIND: Record<string, string> = {
  "both changed": "Changed on both sides",
  "both added": "Added on both sides",
  "both deleted": "Deleted on both sides",
  "deleted by us": "You deleted it and they changed it",
  "deleted by them": "They deleted it and you changed it",
  "added by us": "Only you added it",
  "added by them": "Only they added it",
};
/** Plain words for a conflict kind. An unknown kind shows as Git gave it. */
export const kindWords = (kind: string) => KIND[kind] ?? kind;

/** Conflicts in path order, so the list does not jump between reloads. */
export const sortConflicts = (list: Conflict[]) => [...list].sort((a, b) => (a.path < b.path ? -1 : a.path > b.path ? 1 : 0));

/** The default folder for a new worktree: the place, then the branch as one folder name. */
export function worktreeFolder(place: string, branch: string) {
  const name = branch.trim().replace(/[\\/]+/g, "-");
  if (!place || !name) return "";
  const slash = place.includes("\\") ? "\\" : "/";
  return place.replace(/[\\/]+$/, "") + slash + name;
}

/** The note after an action: what changed, then where Undo is when there is a record. */
export const doneNote = (what: string, done: Done | null | undefined) =>
  done?.action != null ? `${what} Undo is in Recent actions.` : what;

/** "1 file needs a decision" or "3 files need a decision". */
export const needs = (n: number) => `${n} ${n === 1 ? "file needs" : "files need"} a decision.`;

/** What the view offers in each state. See "States" in docs/modules/M17-git.md. */
export const allows = (state: State) => ({
  commit: state === "empty" || state === "ready",
  branches: state === "ready" || state === "detached",
  everything: state === "ready",
  decide: state === "merging" || state === "reverting",
  recent: state === "ready" || state === "detached" || state === "merging" || state === "reverting",
});
