import type { Conflict, State } from "./commits-logic";
import { kindWords, needs } from "./commits-logic";
import { Asks, Confirm, type Kit } from "./commits-ui";

type Props = {
  kit: Kit;
  state: State;
  branch: string | null;
  /** The branch being merged, when this view started the merge. */
  from: string;
  conflicts: Conflict[];
  mergeHooks: boolean;
};

/** The banner during a merge or a revert: the files that need a decision, Finish and Stop. */
export function MergeBanner({ kit, state, branch, from, conflicts, mergeHooks }: Props) {
  const reverting = state === "reverting";
  const title = reverting ? "Reverting a commit"
    : from && branch ? `Merging ${from} into ${branch}`
    : branch ? `Merging into ${branch}` : "Merging";
  const word = reverting ? "revert" : "merge";
  const off = kit.busy || kit.locked;

  const take = (path: string, side: "ours" | "theirs") => void kit.act("git_take", { path, side }, () =>
    side === "ours" ? `Kept your version of ${path}.` : `Took their version of ${path}.`);
  const finish = () => void kit.act("git_finish", {}, () => `The ${word} is finished.`);
  const stop = () => void kit.act("git_abort", {}, () => `The ${word} stopped. Your folder is back to how it was.`);

  return (
    <section className="git-banner" aria-labelledby="git-banner-title">
      <h3 id="git-banner-title">{title}</h3>
      <p id="git-banner-left">{conflicts.length ? needs(conflicts.length) : `Every file has a decision. Finish makes the ${word} commit.`}</p>
      {!!conflicts.length && (
        <ul className="points">
          {conflicts.map((file) => {
            const asking = kit.ask === `take ours ${file.path}` || kit.ask === `take theirs ${file.path}`;
            return (
            <li key={file.path}>
              <span>{file.path}<small>{kindWords(file.kind)}</small></span>
              <div className="git-acts">
                {kit.see(file.path)}
                {!asking && (
                  <>
                    <Asks kit={kit} id={`take ours ${file.path}`} label="Keep mine" name={`Keep your version of ${file.path}`} />
                    <Asks kit={kit} id={`take theirs ${file.path}`} label="Take theirs" name={`Take their version of ${file.path}`} />
                  </>
                )}
              </div>
              {asking && (
                <Confirm kit={kit} say="The file in your folder is replaced with that version."
                  action={kit.ask.startsWith("take ours") ? "Keep mine" : "Take theirs"}
                  onYes={() => take(file.path, kit.ask.startsWith("take ours") ? "ours" : "theirs")} />
              )}
            </li>
            );
          })}
        </ul>
      )}
      {mergeHooks && <p className="quiet">This project runs its own checks when you finish.</p>}
      <div className="git-acts">
        <button type="button" className="btn primary" disabled={off || conflicts.length > 0}
          aria-describedby="git-banner-left" onClick={finish}>Finish</button>
        {kit.ask !== "abort" && (
          <Asks kit={kit} id="abort" label={reverting ? "Stop reverting" : "Stop merging"} name={reverting ? "Stop reverting" : "Stop merging"} />
        )}
      </div>
      {kit.ask === "abort" && (
        <Confirm kit={kit} say={`Your choices in this ${word} are lost. Your folder goes back to how it was.`}
          action={reverting ? "Stop reverting" : "Stop merging"} onYes={stop} />
      )}
    </section>
  );
}
