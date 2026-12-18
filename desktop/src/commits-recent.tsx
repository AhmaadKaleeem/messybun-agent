import type { Action } from "./commits-logic";
import type { Kit } from "./commits-ui";

const at = (ms: number) => new Date(ms).toLocaleString(undefined, { dateStyle: "medium", timeStyle: "short" });

/** The last Git actions in this folder, newest first, each with Undo. */
export function RecentActions({ kit, actions }: { kit: Kit; actions: Action[] }) {
  if (!actions.length) return null;
  const undo = (item: Action) => void kit.act("git_reverse", { id: item.id }, () => `${item.label} is undone.`);
  return (
    <section className="git-part" aria-labelledby="git-recent-title">
      <h3 id="git-recent-title">Recent actions</h3>
      <ul className="points">
        {actions.map((item) => (
          <li key={item.id}>
            {/* The time is in milliseconds here, not seconds like Git's times. */}
            <span>{item.label}<small>{at(item.time)}</small></span>
            <button type="button" className="quiet-btn" disabled={kit.busy || kit.locked}
              aria-label={`Undo ${item.label}`} onClick={() => undo(item)}>Undo</button>
          </li>
        ))}
      </ul>
    </section>
  );
}
