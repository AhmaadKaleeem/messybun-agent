import { useState } from "react";
import { allows, needs, type Branch, type Done, type State } from "./commits-logic";
import { Asks, Confirm, type Kit } from "./commits-ui";

type Props = {
  kit: Kit;
  state: State;
  branch: string | null;
  branches: Branch[];
  mergeHooks: boolean;
  /** Called when a merge stops with files that need a decision. */
  onMergeStopped: (name: string) => void;
};

/** The top line that names the branch, and the Branches menu. */
export function Branches({ kit, state, branch, branches, mergeHooks, onMergeStopped }: Props) {
  const [open, setOpen] = useState(false);
  const [name, setName] = useState("");
  const can = allows(state);
  const off = kit.busy || kit.locked;

  const create = () => void kit.act("git_branch_create", { name: name.trim(), start: null }, () => {
    const made = name.trim();
    setName("");
    return `Created branch ${made}. Switch to it from the list.`;
  });
  const switchTo = (to: string) => void kit.act("git_switch", { name: to }, (done) =>
    `Switched to ${to}.${done.carried ? " Your uncommitted changes came along." : ""}`);
  const remove = (gone: string) => void kit.act("git_branch_delete", { name: gone }, () => `Deleted branch ${gone}.`);
  const merge = (from: string) => void kit.act("git_merge", { name: from }, (done: Done) => {
    if (done.state === "merging") {
      onMergeStopped(from);
      const left = Array.isArray(done.conflicts) ? done.conflicts.length : 0;
      return left ? `The merge stopped. ${needs(left)}` : "The merge stopped before its commit. See what Git said.";
    }
    return `Merged ${from} into ${branch ?? "this folder"}.`;
  });

  return (
    <>
      <div className="git-where">
        <p>{branch ? `On ${branch}` : "Not on a branch"}</p>
        {can.branches && (
          <button type="button" className="quiet-btn" aria-expanded={open} aria-controls="git-branches"
            onClick={() => setOpen(!open)}>Branches</button>
        )}
      </div>
      {can.branches && open && (
        <section id="git-branches" className="git-part" aria-label="Branches">
          <ul className="points">
            {branches.map((item) => {
              const held = !item.current && !!item.worktree;
              return (
                <li key={item.name}>
                  <span>{item.name}<small>{item.current ? "You are on this branch" : held ? "Open in another worktree" : item.merged ? "Merged" : "Not merged yet"}</small></span>
                  <div className="git-acts">
                    {!item.current && !held && (
                      <button type="button" className="quiet-btn" disabled={off} aria-label={`Switch to ${item.name}`}
                        onClick={() => switchTo(item.name)}>Switch</button>
                    )}
                    {can.everything && !item.current && (
                      <button type="button" className="quiet-btn" disabled={off} aria-label={`Merge ${item.name} into ${branch ?? "this folder"}`}
                        onClick={() => merge(item.name)}>Merge</button>
                    )}
                    {can.everything && item.merged && !item.current && !held && kit.ask !== `branch ${item.name}` && (
                      <Asks kit={kit} id={`branch ${item.name}`} label="Delete" name={`Delete branch ${item.name}`} />
                    )}
                  </div>
                  {kit.ask === `branch ${item.name}` && (
                    <Confirm kit={kit} say="The branch name goes away. Its commits stay in Recent actions."
                      action="Delete branch" onYes={() => remove(item.name)} />
                  )}
                </li>
              );
            })}
          </ul>
          {can.everything && mergeHooks && <p className="quiet">This project runs its own checks when you merge.</p>}
          <div className="git-form">
            <input aria-label="New branch name" placeholder="New branch name" maxLength={200} value={name}
              onChange={(event) => setName(event.target.value)}
              onKeyDown={(event) => { if (event.key === "Enter") { event.preventDefault(); if (!off && name.trim()) create(); } }} />
            <button type="button" className="btn" disabled={off || !name.trim()} onClick={create}>
              {state === "detached" ? "New branch here" : "New branch"}
            </button>
          </div>
        </section>
      )}
    </>
  );
}
