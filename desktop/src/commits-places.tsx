import { useState } from "react";
import { worktreeFolder, type Branch, type Tag, type Worktree } from "./commits-logic";
import { Asks, Confirm, type Kit } from "./commits-ui";

/** Tags, each with Delete. Tags are made from Earlier commits. */
export function Tags({ kit, tags }: { kit: Kit; tags: Tag[] }) {
  if (!tags.length) return null;
  const remove = (name: string) => void kit.act("git_tag_delete", { name }, () => `Deleted tag ${name}.`);
  return (
    <section className="git-part" aria-labelledby="git-tags-title">
      <h3 id="git-tags-title">Tags</h3>
      <ul className="points">
        {tags.map((tag) => (
          <li key={tag.name}>
            <span>{tag.name}<small>{tag.text ?? `Commit ${tag.commit.slice(0, 7)}`}</small></span>
            {kit.ask !== `tag ${tag.name}` && <Asks kit={kit} id={`tag ${tag.name}`} label="Delete" name={`Delete tag ${tag.name}`} />}
            {kit.ask === `tag ${tag.name}` && (
              <Confirm kit={kit} say="The tag goes away. You can bring it back from Recent actions."
                action="Delete tag" onYes={() => remove(tag.name)} />
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}

type TreeProps = { kit: Kit; worktrees: Worktree[]; place: string; branches: Branch[] };

/** Worktrees, each with Remove, and a form to add one. */
export function Worktrees({ kit, worktrees, place, branches }: TreeProps) {
  const free = branches.filter((branch) => !branch.worktree);
  const current = branches.find((branch) => branch.current)?.name ?? "";
  const [from, setFrom] = useState("");
  const [fresh, setFresh] = useState("");
  const [folder, setFolder] = useState("");
  const [touched, setTouched] = useState(false);
  const start = from || (fresh.trim() ? current : free[0]?.name ?? "");
  const shown = touched ? folder : worktreeFolder(place, fresh.trim() || start);
  const off = kit.busy || kit.locked;
  const ready = !!shown.trim() && !!start && (!!fresh.trim() || free.some((branch) => branch.name === start));

  const add = () => void kit.act("git_worktree_add", { folder: shown.trim(), branch: start, newBranch: fresh.trim() || null }, (done) => {
    setFresh(""); setFolder(""); setTouched(false); setFrom("");
    return `Added a worktree in ${typeof done.folder === "string" ? done.folder : shown.trim()}.`;
  });
  const remove = (gone: string) => void kit.act("git_worktree_remove", { folder: gone }, () => `Removed the worktree in ${gone}.`);

  return (
    <section className="git-part" aria-labelledby="git-trees-title">
      <h3 id="git-trees-title">Worktrees</h3>
      <ul className="points">
        {worktrees.map((tree) => (
          <li key={tree.folder}>
            <span>{tree.folder}<small>{tree.main ? "This folder" : tree.branch ? `On ${tree.branch}` : "Not on a branch"}</small></span>
            {!tree.main && kit.ask !== `tree ${tree.folder}` && (
              <Asks kit={kit} id={`tree ${tree.folder}`} label="Remove" name={`Remove the worktree in ${tree.folder}`} />
            )}
            {kit.ask === `tree ${tree.folder}` && (
              <Confirm kit={kit} say="The worktree folder is removed. The branch and its commits stay."
                action="Remove worktree" onYes={() => remove(tree.folder)} />
            )}
          </li>
        ))}
      </ul>
      <p className="quiet">A worktree is a second folder with another branch of this project open in it.</p>
      <div className="git-form">
        <label>
          <span>New branch name, or leave empty</span>
          <input maxLength={200} value={fresh} onChange={(event) => setFresh(event.target.value)} />
        </label>
        <label>
          <span>{fresh.trim() ? "Start from" : "Branch"}</span>
          <select value={start} onChange={(event) => setFrom(event.target.value)}>
            {!start && <option value="">No free branch</option>}
            {(fresh.trim() ? branches : free).map((branch) => <option key={branch.name} value={branch.name}>{branch.name}</option>)}
          </select>
        </label>
        <label className="wide">
          <span>Folder</span>
          <input value={shown} onChange={(event) => { setTouched(true); setFolder(event.target.value); }} />
        </label>
        <button type="button" className="btn" disabled={off || !ready} onClick={add}>Add worktree</button>
      </div>
    </section>
  );
}
