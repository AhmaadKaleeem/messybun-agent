import { needs, type Done, type Save } from "./commits-logic";
import { Asks, Confirm, when, type Kit } from "./commits-ui";

/** Saves made with Save aside (Git stash), each with Apply and Delete. */
export function SavedAside({ kit, saves }: { kit: Kit; saves: Save[] }) {
  if (!saves.length) return null;
  const apply = (save: Save) => void kit.act("git_stash_apply", { commit: save.commit }, (done: Done) => {
    const left = Array.isArray(done.conflicts) ? done.conflicts.length : 0;
    return left ? `The save went into your folder. ${needs(left)} The save stays in the list.` : `${save.text} is back in your folder.`;
  });
  const drop = (save: Save) => void kit.act("git_stash_drop", { commit: save.commit }, () => `Deleted the save ${save.text}.`);

  return (
    <section className="git-part" aria-labelledby="git-aside-title">
      <h3 id="git-aside-title">Saved aside</h3>
      <ul className="points">
        {saves.map((save) => (
          <li key={save.commit}>
            <span>{save.text}<small>{when(save.time)}</small></span>
            {!kit.ask.endsWith(` ${save.commit}`) && (
              <div className="git-acts">
                <Asks kit={kit} id={`apply ${save.commit}`} label="Apply" name={`Apply the save ${save.text}`} />
                <Asks kit={kit} id={`drop ${save.commit}`} label="Delete" name={`Delete the save ${save.text}`} />
              </div>
            )}
            {kit.ask === `apply ${save.commit}` && (
              <Confirm kit={kit} say="Saved changes go into your folder. A restore point is saved first."
                action="Apply" onYes={() => apply(save)} />
            )}
            {kit.ask === `drop ${save.commit}` && (
              <Confirm kit={kit} say="The save goes away. You can bring it back from Recent actions."
                action="Delete save" onYes={() => drop(save)} />
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}
